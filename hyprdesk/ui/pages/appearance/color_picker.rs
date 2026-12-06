// Border color picker: saturation/value area, hue slider and hex input.
// Selector de color del borde: área de saturación/valor, deslizador de matiz y campo hex.

use iced::{
    Alignment, Color, Element, Length, Point, Rectangle, mouse,
    widget::{canvas, column, row, slider, text_input},
};

use super::Message;
use crate::backend::common::WindowState;
use crate::backend::common::hyprland::valid_hex_color;
use crate::ui::theme::*;
use crate::ui::widgets::*;

pub fn parse_hex_color(hex: &str) -> Option<Color> {
    let hex = hex.trim().trim_start_matches('#');
    if !valid_hex_color(hex) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color::from_rgb8(r, g, b))
}

fn hex_to_hsv(hex: &str) -> Option<(f32, f32, f32)> {
    let c = parse_hex_color(hex)?;
    let (r, g, b) = (c.r, c.g, c.b);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let v = max;
    let s = if max <= 0.0 { 0.0 } else { delta / max };
    let h = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    Some((h, s, v))
}

fn hsv_to_color(h: f32, s: f32, v: f32) -> Color {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color::from_rgb(r1 + m, g1 + m, b1 + m)
}

pub(super) fn hsv_to_hex(h: f32, s: f32, v: f32) -> String {
    let c = hsv_to_color(h, s, v);
    format!(
        "{:02x}{:02x}{:02x}",
        (c.r * 255.0).round().clamp(0.0, 255.0) as u8,
        (c.g * 255.0).round().clamp(0.0, 255.0) as u8,
        (c.b * 255.0).round().clamp(0.0, 255.0) as u8
    )
}

const MARKER_RADIUS: f32 = 6.0;

struct SvPicker {
    hue: f32,
    sat: f32,
    val: f32,
    window: WindowState,
}

#[derive(Default, Clone, Copy)]
struct SvPickerState {
    dragging: bool,
}

impl canvas::Program<Message> for SvPicker {
    type State = SvPickerState;

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let size = bounds.size();
        let mut frame = canvas::Frame::new(renderer, size);
        let area = canvas::Path::rounded_rectangle(Point::ORIGIN, size, 8.0.into());

        // Saturation left to right, value top to bottom / Saturación de izquierda a derecha, valor de arriba abajo
        let saturation = canvas::gradient::Linear::new(Point::ORIGIN, Point::new(size.width, 0.0))
            .add_stop(0.0, Color::WHITE)
            .add_stop(1.0, hsv_to_color(self.hue, 1.0, 1.0));
        frame.fill(&area, canvas::Gradient::Linear(saturation));
        let value = canvas::gradient::Linear::new(Point::ORIGIN, Point::new(0.0, size.height))
            .add_stop(0.0, Color::TRANSPARENT)
            .add_stop(1.0, Color::BLACK);
        frame.fill(&area, canvas::Gradient::Linear(value));
        frame.stroke(&area, canvas::Stroke::default().with_color(BORDER).with_width(1.0));

        // Marker stays inside the area / El marcador no sale del área
        let marker = Point::new(
            (self.sat * size.width).clamp(MARKER_RADIUS + 2.0, size.width - MARKER_RADIUS - 2.0),
            ((1.0 - self.val) * size.height).clamp(MARKER_RADIUS + 2.0, size.height - MARKER_RADIUS - 2.0),
        );
        let ring = canvas::Path::circle(marker, MARKER_RADIUS);
        frame.fill(&ring, hsv_to_color(self.hue, self.sat, self.val));
        frame.stroke(
            &ring,
            canvas::Stroke::default().with_color(Color::WHITE).with_width(2.0),
        );
        let outline = canvas::Path::circle(marker, MARKER_RADIUS + 1.5);
        frame.stroke(
            &outline,
            canvas::Stroke::default()
                .with_color(color_with_alpha(Color::BLACK, 0.35))
                .with_width(1.0),
        );

        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let saturation_value_at = |position: Point| {
            let saturation = (position.x / bounds.width).clamp(0.0, 1.0);
            let value = (1.0 - position.y / bounds.height).clamp(0.0, 1.0);
            (saturation, value)
        };

        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let position = cursor.position_in(bounds)?;
                state.dragging = true;
                let (saturation, value) = saturation_value_at(position);
                Some(
                    canvas::Action::publish(Message::BorderHsvChanged(self.window, self.hue, saturation, value))
                        .and_capture(),
                )
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if !state.dragging {
                    return None;
                }
                let Some(position) = cursor.position_from(bounds.position()) else {
                    return Some(canvas::Action::capture());
                };
                let (saturation, value) = saturation_value_at(position);
                Some(
                    canvas::Action::publish(Message::BorderHsvChanged(self.window, self.hue, saturation, value))
                        .and_capture(),
                )
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.dragging => {
                state.dragging = false;
                Some(canvas::Action::capture())
            }
            _ => None,
        }
    }

    fn mouse_interaction(&self, state: &Self::State, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        if state.dragging {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

fn resolve_hsv(value: &str, last: Option<(f32, f32, f32)>) -> (f32, f32, f32) {
    let current = value.trim().trim_start_matches('#').to_lowercase();
    if let Some((h, s, v)) = last
        && hsv_to_hex(h, s, v) == current
    {
        return (h, s, v);
    }
    let Some((h, s, v)) = hex_to_hsv(value) else {
        return last.unwrap_or((217.0, 0.66, 0.98));
    };
    match last {
        Some((last_h, last_s, _)) if v <= f32::EPSILON => (last_h, last_s, v),
        Some((last_h, _, _)) if s <= f32::EPSILON => (last_h, s, v),
        _ => (h, s, v),
    }
}

pub fn color_picker(value: &str, last_hsv: Option<(f32, f32, f32)>, window: WindowState) -> Element<'_, Message> {
    let (hue, sat, val) = resolve_hsv(value, last_hsv);

    let picker = canvas(SvPicker { hue, sat, val, window })
        .width(Length::Fill)
        .height(140);

    let hue_slider = slider(0.0..=360.0f32, hue, move |hue| Message::BorderHsvChanged(window, hue, sat, val))
    .step(1.0f32)
    .width(Length::Fill)
    .style(track_slider_style(hsv_to_color(hue, 1.0, 1.0)));

    let hex_input = text_input("89b4fa", value)
        .on_input(move |text| {
            let hex: String = text
                .chars()
                .filter(char::is_ascii_hexdigit)
                .take(6)
                .collect::<String>()
                .to_lowercase();
            Message::BorderColorChanged(window, hex)
        })
        .style(input_style)
        .padding(padding(6.0, 10.0, 6.0, 10.0))
        .width(96);

    column![
        picker,
        row![gradient_slider(hue_slider, HUE_STOPS), hex_input]
            .spacing(12)
            .align_y(Alignment::Center),
    ]
    .spacing(12)
    .padding(padding(0.0, 16.0, 16.0, 16.0))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_hsv_round_trip_for_pure_hues() {
        let (h, s, v) = hex_to_hsv("89b4fa").unwrap();
        assert_eq!(hsv_to_hex(h, s, v), "89b4fa");
    }

    #[test]
    fn known_colors_map_to_the_right_hue() {
        let (h, s, v) = hex_to_hsv("ff0000").unwrap();
        assert!((h - 0.0).abs() < 0.01 && s == 1.0 && v == 1.0);
        let (h, _, _) = hex_to_hsv("00ff00").unwrap();
        assert!((h - 120.0).abs() < 0.01);
        let (h, _, _) = hex_to_hsv("0000ff").unwrap();
        assert!((h - 240.0).abs() < 0.01);
    }

    #[test]
    fn black_and_white_keep_the_last_hue() {
        let last = Some((200.0, 0.8, 0.5));
        assert_eq!(resolve_hsv("000000", last).0, 200.0);
        assert_eq!(resolve_hsv("ffffff", last).0, 200.0);
        let picked = (123.4, 0.01, 0.02);
        assert_eq!(resolve_hsv(&hsv_to_hex(picked.0, picked.1, picked.2), Some(picked)), picked);
    }

    #[test]
    fn full_saturation_and_value_hue_zero_is_pure_red() {
        assert_eq!(hsv_to_hex(0.0, 1.0, 1.0), "ff0000");
    }
}
