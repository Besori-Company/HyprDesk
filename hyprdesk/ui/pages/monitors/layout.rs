// Monitor layout canvas: drag to move, snaps to edges, never overlaps.
// Lienzo de la disposición de monitores: se arrastra, se pega a los bordes y nunca se solapa.

use std::collections::HashMap;

use iced::{Color, Point, Rectangle, Size, alignment, mouse, widget::canvas};

use super::Message;
use crate::backend::features::monitors::Monitor;
use crate::ui::theme::*;

pub type Positions = HashMap<String, (i32, i32)>;

pub struct MonitorCanvas {
    pub monitors: Vec<Monitor>,
    pub positions: Positions,
    pub selected: String,
}

#[derive(Default, Clone, Debug)]
pub struct CanvasState {
    drag: Option<DragState>,
    // Positions while dragging / Posiciones mientras se arrastra
    live_positions: Positions,
    view: CanvasView,
}

// Maps layout pixels to canvas pixels / Convierte píxeles de la disposición a píxeles del lienzo
#[derive(Default, Clone, Copy, Debug)]
struct CanvasView {
    scale: f64,
    offset_x: f64,
    offset_y: f64,
}

impl CanvasView {
    // Rectangle of a monitor on the canvas / Rectángulo de un monitor en el lienzo
    fn rectangle(&self, (x, y): (i32, i32), (width, height): (i32, i32)) -> (f32, f32, f32, f32) {
        (
            (self.offset_x + x as f64 * self.scale) as f32,
            (self.offset_y + y as f64 * self.scale) as f32,
            (width as f64 * self.scale) as f32,
            (height as f64 * self.scale) as f32,
        )
    }
}

#[derive(Clone, Debug)]
struct DragState {
    name: String,
    cursor_start: Point,
    position_start: (i32, i32),
    last_position: (i32, i32),
}

impl MonitorCanvas {
    // Drag position first, then the saved one, then hyprctl's / Primero la del arrastre, luego la guardada, luego la de hyprctl
    fn current_positions(&self, state: &CanvasState) -> Positions {
        self.monitors
            .iter()
            .map(|monitor| {
                let position = state
                    .live_positions
                    .get(&monitor.name)
                    .or_else(|| self.positions.get(&monitor.name))
                    .copied()
                    .unwrap_or((monitor.x, monitor.y));
                (monitor.name.clone(), position)
            })
            .collect()
    }
}

impl canvas::Program<Message> for MonitorCanvas {
    type State = CanvasState;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let positions = self.current_positions(state);

        // Keep the view still while dragging / La vista no se mueve mientras se arrastra
        let view = if state.drag.is_some() {
            state.view
        } else {
            fit_to_canvas(&self.monitors, &positions, bounds.width as f64, bounds.height as f64)
        };

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), Color::from_rgba8(10, 10, 12, 0.071));

        for (index, monitor) in self.monitors.iter().enumerate() {
            let (left, top, width, height) = view.rectangle(positions[&monitor.name], monitor.logical_size());
            let (width, height) = (width.max(4.0), height.max(4.0));
            let selected = monitor.name == self.selected;

            let fill_color = if selected {
                color_with_alpha(ACCENT, 0.9)
            } else {
                Color::from_rgba8(92, 92, 102, 0.800)
            };
            let border_color = if selected {
                Color::from_rgba8(115, 166, 242, 1.0)
            } else {
                Color::from_rgba8(140, 140, 153, 1.0)
            };
            let border_width = if selected { 2.5 } else { 1.5 };

            let path = canvas::Path::rounded_rectangle(Point::new(left, top), Size::new(width, height), 8.0f32.into());
            frame.fill(&path, fill_color);
            frame.stroke(
                &path,
                canvas::Stroke::default()
                    .with_color(border_color)
                    .with_width(border_width),
            );

            let font_size = (8.0f32).max((13.0f32).min(width / 9.0));
            let label = |content: String, y: f32, size: f32, color: Color, weight| canvas::Text {
                content,
                position: Point::new(left + width / 2.0, y),
                color,
                size: iced::Pixels(size),
                font: iced::Font { weight, ..NUNITO },
                align_x: alignment::Horizontal::Center.into(),
                align_y: alignment::Vertical::Center,
                max_width: f32::INFINITY,
                line_height: iced::widget::text::LineHeight::default(),
                shaping: iced::widget::text::Shaping::default(),
            };

            // Number and name / Número y nombre
            frame.fill_text(label(
                (index + 1).to_string(),
                top + height / 2.0 - font_size * 0.75,
                font_size + 4.0,
                Color::WHITE,
                iced::font::Weight::ExtraBold,
            ));
            frame.fill_text(label(
                monitor.name.clone(),
                top + height / 2.0 + font_size * 0.85,
                font_size,
                Color::from_rgba8(255, 255, 255, 0.85),
                iced::font::Weight::Bold,
            ));
        }

        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let cursor_position = cursor.position_in(bounds)?;
                let positions = self.current_positions(state);
                state.view = fit_to_canvas(&self.monitors, &positions, bounds.width as f64, bounds.height as f64);

                let name = monitor_at(&self.monitors, &positions, cursor_position, state.view)?;

                if self.monitors.len() <= 1 {
                    return (name != self.selected).then(|| canvas::Action::publish(Message::CanvasSelected(name)));
                }
                
                let position = positions[&name];
                state.drag = Some(DragState {
                    name: name.clone(),
                    cursor_start: cursor_position,
                    position_start: position,
                    last_position: position,
                });
                state.live_positions = positions;

                if name != self.selected {
                    return Some(canvas::Action::publish(Message::CanvasSelected(name)));
                }
                Some(canvas::Action::request_redraw().and_capture())
            }

            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let drag = state.drag.as_ref()?;
                let Some(cursor_position) = cursor.position_from(bounds.position()) else {
                    return Some(canvas::Action::request_redraw().and_capture());
                };

                let scale = state.view.scale;
                let moved_x = (cursor_position.x - drag.cursor_start.x) as f64 / scale;
                let moved_y = (cursor_position.y - drag.cursor_start.y) as f64 / scale;
                let x = clamp_coordinate((drag.position_start.0 as f64 + moved_x).round() as i32);
                let y = clamp_coordinate((drag.position_start.1 as f64 + moved_y).round() as i32);
                let name = drag.name.clone();

                let (x, y) = snap_to_edges(&self.monitors, &state.live_positions, &name, x, y, scale);
                let snapped = (clamp_coordinate(x), clamp_coordinate(y));
                if let Some(drag) = &mut state.drag {
                    drag.last_position = snapped;
                }
                state.live_positions.insert(name, snapped);
                Some(canvas::Action::request_redraw().and_capture())
            }

            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let drag = state.drag.take()?;
                let (x, y) = drag.last_position;
                let (x, y) = resolve_overlap(
                    &self.monitors,
                    &state.live_positions,
                    &drag.name,
                    x,
                    y,
                    drag.position_start,
                );
                state.live_positions.clear();
                let (x, y) = (clamp_coordinate(x), clamp_coordinate(y));
                Some(canvas::Action::publish(Message::Moved(drag.name, x, y)))
            }

            _ => None,
        }
    }

    fn mouse_interaction(&self, state: &Self::State, _bounds: Rectangle, _cursor: mouse::Cursor) -> mouse::Interaction {
        if state.drag.is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::default()
        }
    }
}

// ── Canvas helpers / Utilidades del lienzo ───────────────────

// Same range the X/Y inputs allow / El mismo rango que permiten los campos X/Y
fn clamp_coordinate(value: i32) -> i32 {
    value.clamp(-super::MAX_COORDINATE, super::MAX_COORDINATE)
}

// Scale and center the whole layout in the canvas / Escala y centra toda la disposición en el lienzo
fn fit_to_canvas(monitors: &[Monitor], positions: &Positions, canvas_width: f64, canvas_height: f64) -> CanvasView {
    let margin = 22.0;
    if monitors.is_empty() {
        return CanvasView {
            scale: 1.0,
            offset_x: margin,
            offset_y: margin,
        };
    }
    let min_x = positions.values().map(|(x, _)| *x).min().unwrap_or(0);
    let min_y = positions.values().map(|(_, y)| *y).min().unwrap_or(0);
    let max_x = monitors
        .iter()
        .map(|monitor| positions[&monitor.name].0 + monitor.logical_size().0)
        .max()
        .unwrap_or(1920);
    let max_y = monitors
        .iter()
        .map(|monitor| positions[&monitor.name].1 + monitor.logical_size().1)
        .max()
        .unwrap_or(1080);
    let layout_width = (max_x - min_x).max(1) as f64;
    let layout_height = (max_y - min_y).max(1) as f64;
    let scale = ((canvas_width - 2.0 * margin) / layout_width)
        .min((canvas_height - 2.0 * margin) / layout_height)
        .min(1.0);
    CanvasView {
        scale,
        offset_x: (canvas_width - layout_width * scale) / 2.0 - min_x as f64 * scale,
        offset_y: (canvas_height - layout_height * scale) / 2.0 - min_y as f64 * scale,
    }
}

// Monitor under the cursor, topmost first / Monitor bajo el cursor, el de arriba primero
fn monitor_at(monitors: &[Monitor], positions: &Positions, cursor: Point, view: CanvasView) -> Option<String> {
    monitors.iter().rev().find_map(|monitor| {
        let (left, top, width, height) = view.rectangle(positions[&monitor.name], monitor.logical_size());
        let inside = cursor.x >= left && cursor.x <= left + width && cursor.y >= top && cursor.y <= top + height;
        inside.then(|| monitor.name.clone())
    })
}

// Sticks to the nearest edge of another monitor / Se pega al borde más cercano de otro monitor
fn snap_to_edges(monitors: &[Monitor], positions: &Positions, name: &str, x: i32, y: i32, scale: f64) -> (i32, i32) {
    let threshold = 18.0 / scale.max(0.001);
    let Some(dragged) = monitors.iter().find(|monitor| monitor.name == name) else {
        return (x, y);
    };
    let (width, height) = dragged.logical_size();
    let (width, height) = (width as f64, height as f64);
    let (raw_x, raw_y) = (x as f64, y as f64);
    let mut snap_x = raw_x;
    let mut snap_y = raw_y;
    let mut best_distance_x = threshold + 1.0;
    let mut best_distance_y = threshold + 1.0;

    for other in monitors.iter().filter(|other| other.name != name) {
        let (other_x, other_y) = positions[&other.name];
        let (other_width, other_height) = other.logical_size();
        let (other_x, other_y) = (other_x as f64, other_y as f64);
        let (other_width, other_height) = (other_width as f64, other_height as f64);

        // Right of it, or left of it / A su derecha, o a su izquierda
        for candidate in [other_x + other_width, other_x - width] {
            let distance = (raw_x - candidate).abs();
            if distance < best_distance_x {
                best_distance_x = distance;
                snap_x = candidate;
            }
        }
        // Below it, or above it / Debajo, o encima
        for candidate in [other_y + other_height, other_y - height] {
            let distance = (raw_y - candidate).abs();
            if distance < best_distance_y {
                best_distance_y = distance;
                snap_y = candidate;
            }
        }
    }

    (
        if best_distance_x <= threshold { snap_x as i32 } else { x },
        if best_distance_y <= threshold { snap_y as i32 } else { y },
    )
}

// Pushes the monitor out of any overlap, along the drag direction / Saca el monitor de cualquier solape, en la dirección del arrastre
fn resolve_overlap(
    monitors: &[Monitor],
    positions: &Positions,
    name: &str,
    x: i32,
    y: i32,
    start: (i32, i32),
) -> (i32, i32) {
    let Some(dragged) = monitors.iter().find(|monitor| monitor.name == name) else {
        return (x, y);
    };
    let (width, height) = dragged.logical_size();
    let mostly_horizontal = (x - start.0).abs() >= (y - start.1).abs();
    let nearest = |value: i32, a: i32, b: i32| {
        if (value - a).abs() <= (value - b).abs() { a } else { b }
    };
    let (mut x, mut y) = (x, y);

    for _ in 0..monitors.len() {
        let before = (x, y);
        for other in monitors.iter().filter(|other| other.name != name) {
            let (other_x, other_y) = positions[&other.name];
            let (other_width, other_height) = other.logical_size();
            let apart = x + width <= other_x
                || x >= other_x + other_width
                || y + height <= other_y
                || y >= other_y + other_height;
            if apart {
                continue;
            }
            if mostly_horizontal {
                x = nearest(x, other_x - width, other_x + other_width);
            } else {
                y = nearest(y, other_y - height, other_y + other_height);
            }
        }
        if (x, y) == before {
            break;
        }
    }
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(name: &str, x: i32, y: i32, width: i32, height: i32) -> Monitor {
        Monitor {
            name: name.to_string(),
            description: None,
            model: None,
            width,
            height,
            refresh_rate: 60.0,
            x,
            y,
            scale: 1.0,
            transform: 0,
            available_modes: Vec::new(),
            mirror_of: "none".to_string(),
            disabled: false,
        }
    }

    fn pair() -> (Vec<Monitor>, Positions) {
        let monitors = vec![monitor("A", 0, 0, 1920, 1080), monitor("B", 1920, 0, 1920, 1080)];
        let positions = monitors.iter().map(|m| (m.name.clone(), (m.x, m.y))).collect();
        (monitors, positions)
    }

    #[test]
    fn a_shallow_overlap_slides_back_the_way_it_came() {
        let (monitors, positions) = pair();
        assert_eq!(
            resolve_overlap(&monitors, &positions, "B", 1800, 0, (1920, 0)),
            (1920, 0)
        );
    }

    #[test]
    fn dragged_past_the_middle_it_lands_on_the_far_side() {
        let (monitors, positions) = pair();
        assert_eq!(
            resolve_overlap(&monitors, &positions, "B", -200, 0, (1920, 0)),
            (-1920, 0)
        );
    }

    #[test]
    fn a_sideways_drag_never_escapes_upwards() {
        let (monitors, positions) = pair();
        let (_, y) = resolve_overlap(&monitors, &positions, "B", 0, 0, (1920, 0));
        assert_eq!(y, 0);
    }

    #[test]
    fn a_free_position_is_left_alone() {
        let (monitors, positions) = pair();
        assert_eq!(
            resolve_overlap(&monitors, &positions, "B", 1920, 1080, (1920, 0)),
            (1920, 1080)
        );
        assert_eq!(
            resolve_overlap(&monitors, &positions, "B", -1920, 0, (1920, 0)),
            (-1920, 0)
        );
    }
}
