// Appearance page: theme, window borders, gaps and effects.
// Página de apariencia: tema, bordes de ventana, espacios y efectos.

mod border_colors;
mod color_picker;
mod preview;
mod theme_switch;

use std::time::{Duration, SystemTime};

use iced::{
    Color, Element, Length, Task,
    widget::{canvas, column, container, slider, toggler},
};

use crate::backend::common::{WindowState, hyprland};
use crate::backend::features::appearance::{self as appearance_backend, Effect, Gaps};
use crate::i18n::t;
use crate::ui::debounced::{Debounced, after};
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;
use border_colors::BorderEditor;
use color_picker::parse_hex_color;
use preview::WindowPreview;
use theme_switch::theme_choice_row;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slider {
    BorderSize,
    Rounding,
    GapsIn,
    GapsOut,
}

impl Slider {
    const ALL: [Slider; 4] = [Slider::BorderSize, Slider::Rounding, Slider::GapsIn, Slider::GapsOut];

    fn delay(self) -> Duration {
        Duration::from_millis(match self {
            Slider::GapsIn | Slider::GapsOut => 150,
            Slider::BorderSize | Slider::Rounding => 120,
        })
    }

    fn confirm_label_key(self) -> &'static str {
        match self {
            Slider::BorderSize => "confirm_border_size",
            Slider::Rounding => "confirm_rounding",
            Slider::GapsIn => "confirm_gaps_in",
            Slider::GapsOut => "confirm_gaps_out",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    SliderChanged(Slider, f64),
    ApplySlider(Slider, u64),
    DarkModeToggled(bool),
    BorderColorChanged(WindowState, String),
    BorderHsvChanged(WindowState, f32, f32, f32),
    BorderPaletteColorPicked(WindowState, String),
    BorderStopSelected(WindowState, usize),
    BorderStopAdded(WindowState),
    BorderStopRemoved(WindowState),
    BorderAngleChanged(WindowState, f64),
    BorderGradientApply(WindowState, u64),
    UseWallustColors,
    DynamicColorsOff,
    EffectToggled(Effect, bool),
    ColorEditorToggled(WindowState),
}

pub struct Appearance {
    available: bool,
    gsettings_available: bool,
    dark_mode: bool,
    border_size: Debounced,
    rounding: Debounced,
    gaps_in: Debounced,
    gaps_out: Debounced,
    active_border: BorderEditor,
    inactive_border: BorderEditor,
    // Border whose color editor is open / Borde con el editor de color abierto
    color_editor: Option<WindowState>,
    wallust_available: bool,
    wallust_mtime: Option<SystemTime>,
    wallust_palette: Vec<(String, String)>,
    blur: bool,
    shadow: bool,
    dim_inactive: bool,
}

impl Appearance {
    pub fn new(shared: &mut Shared) -> Self {
        let border = appearance_backend::current_border_settings();
        let layout = appearance_backend::current_layout_settings();
        let gradients = appearance_backend::saved_border_gradients();
        let live_colors = appearance_backend::live_border_colors();
        let mut page = Self {
            available: crate::backend::features::opacity::hyprctl_available(),
            gsettings_available: appearance_backend::gsettings_available(),
            dark_mode: appearance_backend::system_theme_is_dark(),
            border_size: Debounced::new(border.border_size),
            rounding: Debounced::new(border.rounding),
            gaps_in: Debounced::new(layout.gaps_in),
            gaps_out: Debounced::new(layout.gaps_out),
            active_border: BorderEditor::new(gradients.active, live_colors.active),
            inactive_border: BorderEditor::new(gradients.inactive, live_colors.inactive),
            color_editor: None,
            wallust_available: appearance_backend::wallust_available(),
            wallust_mtime: appearance_backend::wallust_mtime(),
            wallust_palette: appearance_backend::wallust_palette(),
            blur: layout.blur,
            shadow: layout.shadow,
            dim_inactive: layout.dim_inactive,
        };
        // The wallpaper may have changed while closed / El fondo puede haber cambiado estando cerrado
        if shared.config.dynamic_border_color {
            page.sync_wallust_colors(shared);
        }
        page
    }

    fn border(&self, window: WindowState) -> &BorderEditor {
        match window {
            WindowState::Active => &self.active_border,
            WindowState::Inactive => &self.inactive_border,
        }
    }

    fn border_mut(&mut self, window: WindowState) -> &mut BorderEditor {
        match window {
            WindowState::Active => &mut self.active_border,
            WindowState::Inactive => &mut self.inactive_border,
        }
    }

    fn slider(&self, slider: Slider) -> &Debounced {
        match slider {
            Slider::BorderSize => &self.border_size,
            Slider::Rounding => &self.rounding,
            Slider::GapsIn => &self.gaps_in,
            Slider::GapsOut => &self.gaps_out,
        }
    }

    fn slider_mut(&mut self, slider: Slider) -> &mut Debounced {
        match slider {
            Slider::BorderSize => &mut self.border_size,
            Slider::Rounding => &mut self.rounding,
            Slider::GapsIn => &mut self.gaps_in,
            Slider::GapsOut => &mut self.gaps_out,
        }
    }

    fn apply(slider: Slider, value: u32) -> Result<(), String> {
        match slider {
            Slider::BorderSize => appearance_backend::set_border_size(value),
            Slider::Rounding => appearance_backend::set_rounding(value),
            Slider::GapsIn => appearance_backend::set_gaps(Gaps::Inner, value),
            Slider::GapsOut => appearance_backend::set_gaps(Gaps::Outer, value),
        }
    }

    fn palette_hex(&self, slot: &str) -> Option<String> {
        self.wallust_palette
            .iter()
            .find(|(name, _)| name == slot)
            .map(|(_, hex)| hex.clone())
    }

    // Palette slot, or a fixed color picked by hand / Hueco de la paleta, o un color fijo elegido a mano
    fn slot_hex(&self, slot: &str) -> Option<String> {
        self.palette_hex(slot)
            .or_else(|| hyprland::valid_hex_color(slot).then(|| slot.to_string()))
    }

    fn set_selected_slot(&self, shared: &mut Shared, window: WindowState, slot: String) {
        if !shared.config.dynamic_border_color {
            return;
        }
        let selected = self.border(window).selected_stop;
        let slots = wallust_slots_mut(&mut shared.config, window);
        match slots.get_mut(selected) {
            Some(current) => *current = slot,
            None => slots.push(slot),
        }
    }

    // Applies the wallpaper palette to the borders / Aplica la paleta del fondo a los bordes
    fn sync_wallust_colors(&mut self, shared: &mut Shared) {
        self.wallust_palette = appearance_backend::wallust_palette();
        let mut applied = false;
        for window in [WindowState::Active, WindowState::Inactive] {
            let fallback = default_slot(window);
            let colors: Vec<String> = wallust_slots(&shared.config, window)
                .iter()
                .filter_map(|slot| self.slot_hex(slot).or_else(|| self.palette_hex(fallback)))
                .collect();
            if colors.is_empty() {
                continue;
            }
            let border = self.border_mut(window);
            let _ = appearance_backend::set_border_gradient(window, &colors, border.angle);
            border.selected_stop = border.selected_stop.min(colors.len() - 1);
            border.colors = colors;
            border.hsv = None;
            applied = true;
        }
        if applied {
            shared.refresh_conflicts();
        }
        self.wallust_mtime = appearance_backend::wallust_mtime();
    }

    // Called every second: follows wallpaper changes / Se llama cada segundo: sigue los cambios de fondo
    pub fn poll_wallpaper(&mut self, shared: &mut Shared) {
        if shared.config.dynamic_border_color {
            let mtime = appearance_backend::wallust_mtime();
            if mtime.is_some() && mtime != self.wallust_mtime {
                self.sync_wallust_colors(shared);
            }
        }
    }

    fn set_dynamic_colors(&self, enabled: bool, shared: &mut Shared) {
        shared.config.dynamic_border_color = enabled;
        shared.persist();
    }

    // Applies a border gradient after a short delay / Aplica el degradado de un borde tras una breve espera
    fn schedule_border_apply(&mut self, window: WindowState, delay_ms: u64) -> Task<Message> {
        let border = self.border_mut(window);
        border.debounce = border.debounce.wrapping_add(1);
        let stamp = border.debounce;
        after(
            Duration::from_millis(delay_ms),
            Message::BorderGradientApply(window, stamp),
        )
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
                    match Self::apply(slider, value) {
                        Ok(()) => {
                            self.slider_mut(slider).mark_applied(value);
                            shared.start_countdown();
                        }
                        Err(error) => shared.toast_error("toast_appearance_failed", &error),
                    }
                    shared.refresh_conflicts();
                }
                Task::none()
            }
            Message::DarkModeToggled(enabled) => {
                if appearance_backend::set_system_theme(enabled) {
                    self.dark_mode = enabled;
                } else {
                    shared.toast(t("toast_appearance_failed"));
                }
                Task::none()
            }

            Message::BorderColorChanged(window, hex) => {
                if hyprland::valid_hex_color(&hex) {
                    self.set_selected_slot(shared, window, hex.clone());
                }
                let border = self.border_mut(window);
                border.hsv = None;
                border.set_selected_color(hex);
                self.schedule_border_apply(window, 300)
            }
            Message::BorderHsvChanged(window, hue, sat, val) => {
                let hex = color_picker::hsv_to_hex(hue, sat, val);
                self.set_selected_slot(shared, window, hex.clone());
                let border = self.border_mut(window);
                border.hsv = Some((hue, sat, val));
                border.set_selected_color(hex);
                self.schedule_border_apply(window, 300)
            }
            Message::BorderPaletteColorPicked(window, slot) => {
                let Some(hex) = self.palette_hex(&slot) else {
                    return Task::none();
                };
                self.set_selected_slot(shared, window, slot);
                let border = self.border_mut(window);
                border.hsv = None;
                border.set_selected_color(hex);
                self.schedule_border_apply(window, 0)
            }
            Message::BorderStopSelected(window, stop) => {
                self.border_mut(window).selected_stop = stop;
                Task::none()
            }
            Message::BorderStopAdded(window) => {
                let selected = self.border(window).selected_stop;
                self.border_mut(window).add_stop();
                if shared.config.dynamic_border_color {
                    let count = self.border(window).colors.len();
                    let slots = wallust_slots_mut(&mut shared.config, window);
                    let seed = slots
                        .get(selected)
                        .or(slots.last())
                        .cloned()
                        .unwrap_or_else(|| default_slot(window).into());
                    slots.resize(count, seed);
                    shared.persist();
                }
                self.color_editor = Some(window);
                self.schedule_border_apply(window, 0)
            }
            Message::BorderStopRemoved(window) => {
                let border = self.border(window);
                let index = border.selected_stop.min(border.colors.len().saturating_sub(1));
                if self.border_mut(window).remove_stop() {
                    if shared.config.dynamic_border_color {
                        let slots = wallust_slots_mut(&mut shared.config, window);
                        if index < slots.len() && slots.len() > 1 {
                            slots.remove(index);
                            shared.persist();
                        }
                    }
                    return self.schedule_border_apply(window, 0);
                }
                Task::none()
            }
            Message::BorderAngleChanged(window, value) => {
                self.border_mut(window).angle = value as u32;
                self.schedule_border_apply(window, 150)
            }
            Message::BorderGradientApply(window, stamp) => {
                let border = self.border(window);
                let all_valid =
                    !border.colors.is_empty() && border.colors.iter().all(|hex| hyprland::valid_hex_color(hex));
                if stamp != border.debounce || !all_valid {
                    return Task::none();
                }
                if let Err(error) = appearance_backend::set_border_gradient(window, &border.colors, border.angle) {
                    shared.toast_error("toast_appearance_failed", &error);
                }
                if shared.config.dynamic_border_color {
                    shared.persist();
                }
                Task::none()
            }
            Message::UseWallustColors => {
                self.set_dynamic_colors(true, shared);
                self.sync_wallust_colors(shared);
                Task::none()
            }
            Message::DynamicColorsOff => {
                self.set_dynamic_colors(false, shared);
                Task::none()
            }
            Message::EffectToggled(effect, enabled) => {
                let field = match effect {
                    Effect::Blur => &mut self.blur,
                    Effect::Shadow => &mut self.shadow,
                    Effect::DimInactive => &mut self.dim_inactive,
                };
                let before = *field;
                *field = enabled;
                if let Err(error) = appearance_backend::set_effect(effect, enabled) {
                    *field = before;
                    shared.toast_error("toast_appearance_failed", &error);
                }
                Task::none()
            }
            Message::ColorEditorToggled(window) => {
                self.color_editor = if self.color_editor == Some(window) {
                    None
                } else {
                    Some(window)
                };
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

    pub fn revert(&mut self) {
        for slider in Slider::ALL {
            if let Some(previous) = self.slider_mut(slider).take_revert() {
                let _ = Self::apply(slider, previous);
            }
        }
    }

    // ── View / Vista ─────────────────────────────────────────

    pub fn view<'a>(&'a self, shared: &'a Shared) -> Element<'a, Message> {
        let mut elements: Vec<Element<_>> = vec![page_title(t("title_appearance"))];

        // Live preview of everything below / Vista previa en vivo de todo lo de abajo
        elements.push(card(
            None::<&str>,
            vec![
                container(canvas(self.preview()).width(Length::Fill).height(220))
                    .padding(10)
                    .into(),
            ],
        ));

        // System theme / Tema del sistema
        elements.push(card(
            Some(t("section_system_theme")),
            vec![if self.gsettings_available {
                info_row(
                    Icon::Moon,
                    t("row_dark_mode"),
                    Some(t("row_dark_mode_sub")),
                    ACCENT,
                    Some(theme_choice_row(self.dark_mode)),
                )
            } else {
                info_row(
                    Icon::Warning,
                    t("row_tool_missing"),
                    Some(t("row_gsettings_missing_sub")),
                    AMBER,
                    None,
                )
            }],
        ));

        if !self.available {
            elements.push(card(
                None::<&str>,
                vec![info_row(
                    Icon::Warning,
                    t("row_tool_missing"),
                    Some(t("row_hyprctl_missing_sub")),
                    AMBER,
                    None,
                )],
            ));
            return page_content(elements);
        }

        // Windows: border, rounding and gaps / Ventanas: borde, redondeo y espacios
        let mut window_rows = vec![
            self.value_row(
                Slider::BorderSize,
                t("row_border_size"),
                t("row_border_size_sub"),
                0.0..=10.0,
            ),
            card_separator(),
            self.value_row(Slider::Rounding, t("row_rounding"), t("row_rounding_sub"), 0.0..=24.0),
            card_separator(),
            self.value_row(Slider::GapsIn, t("row_gaps_in"), t("row_gaps_in_sub"), 0.0..=30.0),
            card_separator(),
            self.value_row(Slider::GapsOut, t("row_gaps_out"), t("row_gaps_out_sub"), 0.0..=50.0),
        ];
        // The user's config overrides the borders / La config del usuario pisa los bordes
        if shared.conflicts.border_size || shared.conflicts.rounding {
            window_rows.push(card_separator());
            window_rows.push(info_row(
                Icon::Warning,
                t("row_overridden"),
                Some(t("row_overridden_sub")),
                AMBER,
                None,
            ));
        }
        elements.push(card(Some(t("section_windows")), window_rows));

        // Border colors / Colores del borde
        let mut color_rows: Vec<Element<_>> = Vec::new();
        if self.wallust_available {
            let toggle = toggler(shared.config.dynamic_border_color)
                .on_toggle(|enabled| {
                    if enabled {
                        Message::UseWallustColors
                    } else {
                        Message::DynamicColorsOff
                    }
                })
                .size(22)
                .style(toggler_style(ACCENT));
            color_rows.push(info_row_compact(
                Icon::Image,
                t("row_dynamic_border_color"),
                Some(t("row_dynamic_border_color_sub")),
                ACCENT,
                Some(toggle.into()),
            ));
            color_rows.push(card_separator());
        }
        color_rows.extend(self.color_row(shared, WindowState::Active));
        color_rows.push(card_separator());
        color_rows.extend(self.color_row(shared, WindowState::Inactive));
        elements.push(card(Some(t("section_border_colors")), color_rows));

        // Effects / Efectos
        let effect = |title: &str, subtitle: &str, enabled: bool, kind: appearance_backend::Effect| {
            let toggle = toggler(enabled)
                .on_toggle(move |value| Message::EffectToggled(kind, value))
                .size(22)
                .style(toggler_style(ACCENT));
            info_row_compact(Icon::Eye, t(title), Some(t(subtitle)), ACCENT, Some(toggle.into()))
        };
        elements.push(card(
            Some(t("section_effects")),
            vec![
                effect("row_blur", "row_blur_sub", self.blur, appearance_backend::Effect::Blur),
                card_separator(),
                effect(
                    "row_shadow",
                    "row_shadow_sub",
                    self.shadow,
                    appearance_backend::Effect::Shadow,
                ),
                card_separator(),
                effect(
                    "row_dim_inactive",
                    "row_dim_inactive_sub",
                    self.dim_inactive,
                    appearance_backend::Effect::DimInactive,
                ),
            ],
        ));

        page_content(elements)
    }

    // Pixel setting: title with ⓘ and value on top, slider underneath / Ajuste en píxeles: título con ⓘ y valor arriba, deslizador debajo
    fn value_row(
        &self,
        slider: Slider,
        title: String,
        subtitle: String,
        range: std::ops::RangeInclusive<f64>,
    ) -> Element<'_, Message> {
        let value = self.slider(slider).value;
        stepped_row(title, subtitle, value, "px", 1.0, range, move |value| {
            Message::SliderChanged(slider, value)
        })
    }

    fn preview(&self) -> WindowPreview {
        // Saved, else session, else Hyprland default / Guardado, si no la sesión, si no el de Hyprland
        let colors_or_fallback = |border: &BorderEditor, fallback: &str| -> Vec<Color> {
            let saved: Vec<Color> = border.colors.iter().filter_map(|hex| parse_hex_color(hex)).collect();
            if !saved.is_empty() {
                return saved;
            }
            vec![
                border
                    .live_color
                    .as_deref()
                    .and_then(parse_hex_color)
                    .or_else(|| parse_hex_color(fallback))
                    .unwrap_or(BORDER),
            ]
        };
        WindowPreview {
            border: self.border_size.value as f32,
            rounding: self.rounding.value as f32,
            gaps_in: self.gaps_in.value as f32,
            gaps_out: self.gaps_out.value as f32,
            active: colors_or_fallback(&self.active_border, "33ccff"),
            inactive: colors_or_fallback(&self.inactive_border, "595959"),
            angles: [self.active_border.angle as f32, self.inactive_border.angle as f32],
            shadow: self.shadow,
            dim: self.dim_inactive,
            dark: self.dark_mode,
        }
    }
}

fn stepped_row<'a>(
    title: String,
    subtitle: String,
    value: u32,
    unit: &str,
    step: f64,
    range: std::ops::RangeInclusive<f64>,
    on_change: impl Fn(f64) -> Message + 'a,
) -> Element<'a, Message> {
    let value_slider = slider(range, value as f64, on_change)
        .step(step)
        .width(Length::Fill)
        .style(slider_style(ACCENT));
    column![
        info_row_compact(
            Icon::Grid,
            title,
            Some(subtitle),
            ACCENT,
            Some(value_badge(format!("{value}{unit}"), ACCENT))
        ),
        slider_row(value_slider),
    ]
    .into()
}

fn default_slot(window: WindowState) -> &'static str {
    match window {
        WindowState::Active => "color4",
        WindowState::Inactive => "color8",
    }
}

fn wallust_slots(config: &crate::config::Config, window: WindowState) -> &Vec<String> {
    match window {
        WindowState::Active => &config.wallust_active,
        WindowState::Inactive => &config.wallust_inactive,
    }
}

fn wallust_slots_mut(config: &mut crate::config::Config, window: WindowState) -> &mut Vec<String> {
    match window {
        WindowState::Active => &mut config.wallust_active,
        WindowState::Inactive => &mut config.wallust_inactive,
    }
}
