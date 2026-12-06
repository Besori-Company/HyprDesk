// Border color row: presets, gradient stops and the color editor.
// Fila de color del borde: predefinidos, paradas del degradado y el editor de color.

use iced::{
    Alignment, Color, Element, Length,
    widget::{button, container, row, text},
};

use super::color_picker::{color_picker, parse_hex_color};
use super::{Appearance, Message, stepped_row};
use crate::backend::common::WindowState;
use crate::backend::features::appearance::BorderGradient;
use crate::i18n::t;
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;

// One border's gradient while it is edited / El degradado de un borde mientras se edita
pub(super) struct BorderEditor {
    pub(super) colors: Vec<String>,
    pub(super) selected_stop: usize,
    pub(super) angle: u32,
    pub(super) debounce: u64,
    pub(super) live_color: Option<String>,
    pub(super) hsv: Option<(f32, f32, f32)>,
}

impl BorderEditor {
    pub(super) fn new(gradient: BorderGradient, live_color: Option<String>) -> Self {
        Self {
            colors: gradient.colors,
            selected_stop: 0,
            angle: gradient.angle,
            debounce: 0,
            live_color,
            hsv: None,
        }
    }

    // Replaces the selected color, or adds it if there is none / Cambia el color elegido, o lo añade si no hay
    pub(super) fn set_selected_color(&mut self, hex: String) {
        match self.colors.get_mut(self.selected_stop) {
            Some(stop) => *stop = hex,
            None => {
                self.colors.push(hex);
                self.selected_stop = self.colors.len() - 1;
            }
        }
    }

    // A new stop copies the selected one / Una parada nueva copia la seleccionada
    pub(super) fn add_stop(&mut self) {
        let seed = self
            .colors
            .get(self.selected_stop)
            .cloned()
            .or_else(|| self.live_color.clone())
            .unwrap_or_else(|| "595959".into());
        if self.colors.is_empty() {
            self.colors.push(seed.clone());
        }
        self.colors.push(seed);
        self.selected_stop = self.colors.len() - 1;
    }

    // False if only one color is left / False si solo queda un color
    pub(super) fn remove_stop(&mut self) -> bool {
        if self.colors.len() <= 1 {
            return false;
        }
        let selected = self.selected_stop.min(self.colors.len() - 1);
        self.colors.remove(selected);
        self.selected_stop = selected.saturating_sub(1);
        true
    }
}

impl Appearance {
    pub(super) fn color_row<'a>(&'a self, shared: &'a Shared, window: WindowState) -> Vec<Element<'a, Message>> {
        let border = self.border(window);
        let (title, presets) = match window {
            WindowState::Active => (t("row_active_border_color"), ACTIVE_PRESETS),
            WindowState::Inactive => (t("row_inactive_border_color"), INACTIVE_PRESETS),
        };
        let stops = &border.colors;
        let selected_stop = border.selected_stop.min(stops.len().saturating_sub(1));
        let live = &border.live_color;
        let value: &str = stops
            .get(selected_stop)
            .map(String::as_str)
            .or(live.as_deref())
            .unwrap_or("");
        let current = value.trim().trim_start_matches('#').to_lowercase();
        let editing = self.color_editor == Some(window);
        let is_custom = !current.is_empty() && !presets.contains(&current.as_str());
        let dynamic = shared.config.dynamic_border_color && !self.wallust_palette.is_empty();
        let selected_slot = super::wallust_slots(&shared.config, window).get(selected_stop);
        let from_palette = dynamic && selected_slot.is_some_and(|slot| self.palette_hex(slot).is_some());

        // Presets apply to the stop being edited / Los predefinidos se aplican a la parada que se edita
        let mut swatches: Vec<Element<_>> = presets
            .iter()
            .map(|hex| {
                let color = parse_hex_color(hex).unwrap_or(BORDER);
                swatch(
                    color_dot(color, 22.0),
                    !from_palette && current == *hex,
                    Message::BorderColorChanged(window, hex.to_string()),
                )
            })
            .collect();
        let custom_dot: Element<_> = if is_custom {
            color_dot(parse_hex_color(&current).unwrap_or(BORDER), 22.0)
        } else {
            round_icon(Icon::Palette, 22.0)
        };
        swatches.push(swatch(
            custom_dot,
            editing || (is_custom && !from_palette),
            Message::ColorEditorToggled(window),
        ));

        // Gradient stops: select, add or remove / Paradas del degradado: elegir, añadir o quitar
        let mut title_row: Vec<Element<_>> = vec![
            text(title)
                .size(14)
                .color(TEXT)
                .font(iced::Font {
                    weight: iced::font::Weight::Semibold,
                    ..NUNITO
                })
                .into(),
        ];
        let shown: Vec<String> = if stops.is_empty() {
            live.iter().cloned().collect()
        } else {
            stops.clone()
        };
        for (index, hex) in shown.iter().enumerate() {
            let color = parse_hex_color(hex).unwrap_or(BORDER);
            let selected = shown.len() > 1 && index == selected_stop;
            title_row.push(swatch(
                color_dot(color, 16.0),
                selected,
                Message::BorderStopSelected(window, index),
            ));
        }
        if shown.len() < MAX_STOPS {
            title_row.push(tip(
                small_round_button("+", Message::BorderStopAdded(window)),
                t("tip_add_color"),
            ));
        }
        if shown.len() > 1 {
            title_row.push(tip(
                small_round_button("×", Message::BorderStopRemoved(window)),
                t("tip_remove_color"),
            ));
        }

        let mut rows = vec![
            container(
                row![
                    row(title_row).spacing(4).align_y(Alignment::Center).width(Length::Fill),
                    row(swatches).spacing(4).align_y(Alignment::Center),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding(padding(0.0, 16.0, 0.0, 16.0))
            .height(54)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into(),
        ];
        if dynamic {
            let mut seen: Vec<&str> = Vec::new();
            let mut palette: Vec<Element<_>> = Vec::new();
            // Same color twice is shown once / Un color repetido se muestra una vez
            for (slot, hex) in &self.wallust_palette {
                if seen.contains(&hex.as_str()) {
                    continue;
                }
                seen.push(hex);
                palette.push(swatch(
                    color_dot(parse_hex_color(hex).unwrap_or(BORDER), 20.0),
                    from_palette && selected_slot.is_some_and(|picked| {
                        picked == slot || self.wallust_palette.iter().any(|(s, h)| s == picked && h == hex)
                    }),
                    Message::BorderPaletteColorPicked(window, slot.clone()),
                ));
            }
            rows.push(
                container(iced::widget::row(palette).spacing(2).wrap())
                    .padding(padding(0.0, 16.0, 12.0, 16.0))
                    .width(Length::Fill)
                    .into(),
            );
        }
        if editing {
            rows.push(color_picker(value, border.hsv, window));
        }
        if shown.len() > 1 {
            rows.push(stepped_row(
                t("row_gradient_angle"),
                t("row_gradient_angle_sub"),
                border.angle,
                "°",
                15.0,
                0.0..=345.0,
                move |value| Message::BorderAngleChanged(window, value),
            ));
        }
        rows
    }
}

// ── Border color presets / Colores de borde predefinidos ─────
// Active: GNOME accents. Inactive: neutrals / Activo: acentos de GNOME. Inactivo: neutros

const ACTIVE_PRESETS: &[&str] = &[
    "3584e4", "2190a4", "3a944a", "c88800", "ed5b00", "e62d42", "d56199", "9141ac", "6f8396",
];
const INACTIVE_PRESETS: &[&str] = &["595959", "3d3d46", "8b8b96", "c0c0c8", "ffffff"];

const MAX_STOPS: usize = 4;

fn tip<'a>(content: Element<'a, Message>, label: String) -> Element<'a, Message> {
    iced::widget::tooltip(
        content,
        container(text(label).size(12).color(Color::WHITE))
            .padding(padding(5.0, 9.0, 5.0, 9.0))
            .style(|_| container::Style {
                background: Some(iced::Background::Color(Color::from_rgba8(36, 36, 40, 0.96))),
                border: iced::Border {
                    radius: 8.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }),
        iced::widget::tooltip::Position::Top,
    )
    .gap(6)
    .into()
}

fn small_round_button<'a>(label: &'static str, on_press: Message) -> Element<'a, Message> {
    button(
        container(text(label).size(13).color(SUBTEXT).font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..NUNITO
        }))
        .width(20)
        .height(20)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center),
    )
    .padding(2)
    .style(|_, status| button::Style {
        background: Some(iced::Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => color_with_alpha(TEXT, 0.12),
            _ => color_with_alpha(TEXT, 0.06),
        })),
        border: iced::Border {
            radius: 12.0.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press(on_press)
    .into()
}

fn round_icon<'a>(icon: Icon, size: f32) -> Element<'a, Message> {
    container(icon_svg(icon, size * 0.6, SUBTEXT))
        .width(size)
        .height(size)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(color_with_alpha(TEXT, 0.06))),
            border: iced::Border {
                radius: (size / 2.0).into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

fn color_dot<'a>(color: Color, size: f32) -> Element<'a, Message> {
    container(text(""))
        .width(size)
        .height(size)
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(color)),
            border: iced::Border {
                color: color_with_alpha(Color::BLACK, 0.12),
                width: 1.0,
                radius: (size / 2.0).into(),
            },
            ..Default::default()
        })
        .into()
}

// Ring around the selected color / Anillo alrededor del color elegido
fn swatch<'a>(dot: Element<'a, Message>, selected: bool, on_press: Message) -> Element<'a, Message> {
    button(container(dot).padding(2).style(move |_| container::Style {
        border: iced::Border {
            color: if selected { TEXT } else { Color::TRANSPARENT },
            width: 2.0,
            radius: 30.0.into(),
        },
        ..Default::default()
    }))
    .padding(0)
    .style(|_, _| button::Style::default())
    .on_press(on_press)
    .into()
}
