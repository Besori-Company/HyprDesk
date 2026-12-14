// Brightness page: screen brightness and night light.
// Página de brillo: brillo de pantalla y luz nocturna.

use std::time::Duration;

use iced::{
    Element, Length, Task,
    widget::{slider, toggler},
};

use crate::backend::features::brightness::{self as brightness_backend, night_light};
use crate::config::Config;
use crate::i18n::t;
use crate::ui::debounced::{Debounced, after};
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slider {
    Brightness,
    NightTemp,
}

impl Slider {
    const ALL: [Slider; 2] = [Slider::Brightness, Slider::NightTemp];

    fn delay(self) -> Duration {
        Duration::from_millis(match self {
            Slider::Brightness => 120,
            Slider::NightTemp => 400,
        })
    }

    fn confirm_label_key(self) -> &'static str {
        match self {
            Slider::Brightness => "confirm_brightness",
            Slider::NightTemp => "confirm_night_temp",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    SliderChanged(Slider, f64),
    ApplySlider(Slider, u64),
    NightModeToggled(bool),
    NightCheck,
    Refresh,
}

pub const REFRESH: Duration = Duration::from_secs(1);

pub struct Brightness {
    brightness: Debounced,
    brightness_available: bool,
    brightness_method: String,
    night_mode: bool,
    night_temp: Debounced,
    night_available: bool,
}

// Checks a bit later whether the night light worked / Comprueba poco después si la luz nocturna funcionó
fn check_night_light_later() -> Task<Message> {
    after(Duration::from_secs(4), Message::NightCheck)
}

impl Brightness {
    pub fn new(config: &Config) -> Self {
        let (method_name, available) = brightness_backend::brightness_method();
        let brightness = if available {
            brightness_backend::current_brightness(config)
        } else {
            config.brightness
        };
        Self {
            brightness: Debounced::new(brightness),
            brightness_available: available,
            brightness_method: method_name.to_string(),
            night_mode: config.night_mode,
            night_temp: Debounced::new(config.night_temp),
            night_available: night_light::night_tool_available(),
        }
    }

    fn slider(&self, slider: Slider) -> &Debounced {
        match slider {
            Slider::Brightness => &self.brightness,
            Slider::NightTemp => &self.night_temp,
        }
    }

    fn slider_mut(&mut self, slider: Slider) -> &mut Debounced {
        match slider {
            Slider::Brightness => &mut self.brightness,
            Slider::NightTemp => &mut self.night_temp,
        }
    }

    // Pushes a value to the screen and saves it / Lleva un valor a la pantalla y lo guarda
    fn apply(&self, slider: Slider, value: u32, shared: &mut Shared) {
        match slider {
            Slider::Brightness => {
                brightness_backend::set_brightness(value, &shared.config);
                shared.config.brightness = value;
            }
            Slider::NightTemp => {
                night_light::apply_night_mode(self.night_mode, value, self.brightness.value);
                shared.config.night_temp = value;
            }
        }
        shared.persist();
    }

    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::SliderChanged(slider, value) => {
                let stamp = self.slider_mut(slider).change(value as u32);
                after(slider.delay(), Message::ApplySlider(slider, stamp))
            }
            Message::ApplySlider(slider, stamp) => {
                if self.slider(slider).is_latest(stamp) {
                    let value = self.slider(slider).value;
                    self.apply(slider, value, shared);
                    self.slider_mut(slider).mark_applied(value);
                    shared.start_countdown();
                }
                if slider == Slider::NightTemp {
                    return check_night_light_later();
                }
                Task::none()
            }
            Message::NightModeToggled(enabled) => {
                self.night_mode = enabled;
                shared.config.night_mode = enabled;
                night_light::apply_night_mode(enabled, self.night_temp.value, self.brightness.value);
                shared.persist();
                check_night_light_later()
            }
            // Follows the keyboard keys / Sigue las teclas del teclado
            Message::Refresh => {
                // Slider change still pending / Cambio del deslizador pendiente
                if self.brightness.value != self.brightness.applied {
                    return Task::none();
                }
                // Over 1 % is an outside change / Más de 1 % es un cambio externo
                if let Some(percent) = brightness_backend::backlight_percent()
                    && percent.abs_diff(self.brightness.applied) > 1
                {
                    self.brightness.keep();
                    self.brightness.value = percent;
                    self.brightness.applied = percent;
                    shared.config.brightness = percent;
                }
                Task::none()
            }
            Message::NightCheck => {
                if night_light::take_gamma_failure() {
                    shared.toast(t("toast_night_failed"));
                }
                Task::none()
            }
        }
    }

    // ── Keep / revert / Mantener / revertir ──────────────────

    pub fn pending_labels(&self) -> Vec<String> {
        Slider::ALL
            .into_iter()
            .filter(|slider| self.slider(*slider).is_pending())
            .map(|slider| t(slider.confirm_label_key()))
            .collect()
    }

    pub fn keep(&mut self) {
        for slider in Slider::ALL {
            self.slider_mut(slider).keep();
        }
    }

    // Brightness first: the night light uses it / Primero el brillo: la luz nocturna lo usa
    pub fn revert(&mut self, shared: &mut Shared) {
        for slider in Slider::ALL {
            if let Some(previous) = self.slider_mut(slider).take_revert() {
                self.apply(slider, previous, shared);
            }
        }
    }

    // ── View / Vista ─────────────────────────────────────────

    pub fn view(&self) -> Element<'_, Message> {
        let method_label = t("active_method").replace("{}", &self.brightness_method);
        let brightness_badge = value_badge(format!("{}%", self.brightness.value), AMBER);
        let brightness_row = info_row_compact(
            Icon::Sun,
            t("row_brightness"),
            Some(method_label),
            AMBER,
            Some(brightness_badge),
        );

        let brightness_slider = slider(10.0..=100.0f64, self.brightness.value as f64, |value| {
            Message::SliderChanged(Slider::Brightness, value)
        })
        .step(1.0)
        .width(Length::Fill)
        .style(slider_style(ACCENT));

        let brightness_card = card(
            Some(t("section_main_display")),
            if self.brightness_available {
                vec![brightness_row, slider_row(brightness_slider)]
            } else {
                vec![info_row(
                    Icon::Warning,
                    t("row_tool_missing"),
                    Some(t("row_brightnessctl_missing_sub")),
                    AMBER,
                    None,
                )]
            },
        );

        let night_rows = if self.night_available {
            let night_toggle = toggler(self.night_mode)
                .on_toggle(Message::NightModeToggled)
                .size(22)
                .style(toggler_style(ACCENT));
            let night_row = info_row_compact(
                Icon::Moon,
                t("row_enable_night"),
                Some(t("row_enable_night_sub")),
                AMBER,
                Some(night_toggle.into()),
            );

            let temp_badge = value_badge(format!("{} K", self.night_temp.value), AMBER);
            let temp_row = info_row_compact(
                Icon::Thermometer,
                t("row_color_temp"),
                Some(t("row_color_temp_sub")),
                AMBER,
                Some(temp_badge),
            );

            let temp_slider = slider(1000.0..=6500.0f64, self.night_temp.value as f64, |value| {
                Message::SliderChanged(Slider::NightTemp, value)
            })
            .step(100.0)
            .width(Length::Fill)
            .style(slider_style(ACCENT));

            vec![night_row, card_separator(), temp_row, slider_row(temp_slider)]
        } else {
            vec![info_row(
                Icon::Warning,
                t("row_tool_missing"),
                Some(t("row_tool_missing_sub")),
                AMBER,
                None,
            )]
        };
        let night_card = card(Some(t("section_night_light")), night_rows);

        page_content(vec![page_title(t("title_brightness")), brightness_card, night_card])
    }
}
