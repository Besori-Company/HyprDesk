// Miniature desktop that shows borders, gaps and effects live.
// Escritorio en miniatura que muestra bordes, espacios y efectos en vivo.

use iced::{Color, Point, Rectangle, Size, mouse, widget::canvas};

use super::Message;
use crate::ui::theme::*;

pub struct WindowPreview {
    pub border: f32,
    pub rounding: f32,
    pub gaps_in: f32,
    pub gaps_out: f32,
    pub active: Vec<Color>,
    pub inactive: Vec<Color>,
    pub angles: [f32; 2],
    pub shadow: bool,
    pub dim: bool,
    pub dark: bool,
}

// Real pixels to miniature pixels / Píxeles reales a píxeles de la miniatura
const PREVIEW_SCALE: f32 = 0.6;

#[derive(Clone, Copy)]
enum Pane {
    Terminal,
    Files,
    Editor,
}

fn fill_rounded_rect(
    frame: &mut canvas::Frame,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    radius: f32,
    color: Color,
) {
    if width > 0.5 && height > 0.5 {
        let radius = radius.min(width / 2.0).min(height / 2.0);
        frame.fill(
            &canvas::Path::rounded_rectangle(Point::new(left, top), Size::new(width, height), radius.into()),
            color,
        );
    }
}

impl WindowPreview {
    fn surface(&self) -> Color {
        if self.dark {
            Color::from_rgb8(0x2a, 0x2a, 0x30)
        } else {
            Color::WHITE
        }
    }

    fn ink(&self, alpha: f32) -> Color {
        if self.dark {
            color_with_alpha(Color::WHITE, alpha)
        } else {
            color_with_alpha(Color::BLACK, alpha * 0.8)
        }
    }

    // Fake content inside each window / Contenido de ejemplo dentro de cada ventana
    fn pane(&self, frame: &mut canvas::Frame, pane: Pane, area: Rectangle, radius: f32) {
        let Rectangle {
            x: left,
            y: top,
            width,
            height,
        } = area;
        let inner = radius * 0.3 + 6.0;
        let (content_x, content_y, content_width, content_height) =
            (left + inner, top + inner, width - 2.0 * inner, height - 2.0 * inner);
        if content_width < 10.0 || content_height < 8.0 {
            return;
        }
        let fits = |row_y: f32, row_h: f32| row_y + row_h <= content_y + content_height;

        match pane {
            Pane::Terminal => {
                let palette = [
                    Color::from_rgb8(0xa6, 0xe3, 0xa1),
                    Color::from_rgb8(0x89, 0xb4, 0xfa),
                    Color::from_rgb8(0xf9, 0xe2, 0xaf),
                    Color::from_rgb8(0xcb, 0xa6, 0xf7),
                ];
                let lines: [(usize, f32); 7] = [(0, 0.55), (1, 0.8), (2, 0.4), (1, 0.7), (3, 0.5), (0, 0.65), (2, 0.3)];
                let mut row_y = content_y;
                for (index, (color, length)) in lines.iter().enumerate() {
                    if !fits(row_y, 3.0) {
                        break;
                    }
                    if index % 3 == 0 {
                        // Prompt: arrow + command / Prompt: flecha + orden
                        fill_rounded_rect(frame, content_x, row_y, 4.0, 3.0, 1.5, palette[0]);
                        fill_rounded_rect(
                            frame,
                            content_x + 6.0,
                            row_y,
                            (content_width - 6.0) * length,
                            3.0,
                            1.5,
                            palette[*color],
                        );
                    } else {
                        fill_rounded_rect(
                            frame,
                            content_x,
                            row_y,
                            content_width * length,
                            3.0,
                            1.5,
                            color_with_alpha(Color::WHITE, 0.35),
                        );
                    }
                    row_y += 7.0;
                }
                if fits(row_y, 4.0) {
                    fill_rounded_rect(frame, content_x, row_y, 4.0, 3.0, 1.5, palette[0]);
                    fill_rounded_rect(
                        frame,
                        content_x + 6.0,
                        row_y - 0.5,
                        3.0,
                        4.0,
                        0.5,
                        color_with_alpha(Color::WHITE, 0.8),
                    );
                }
            }
            Pane::Files => {
                // Sidebar, then a grid of folders / Barra lateral y luego una cuadrícula de carpetas
                let sidebar_width = (content_width * 0.28).min(46.0);
                fill_rounded_rect(
                    frame,
                    content_x - inner + 2.0,
                    content_y - inner + 2.0,
                    sidebar_width + inner - 2.0,
                    height - 4.0,
                    (radius - 2.0).max(0.0),
                    self.ink(0.04),
                );
                let mut row_y = content_y + 1.0;
                for (index, length) in [0.8, 0.6, 0.7, 0.5].iter().enumerate() {
                    if !fits(row_y, 3.0) {
                        break;
                    }
                    let color = if index == 0 {
                        color_with_alpha(ACCENT, 0.7)
                    } else {
                        self.ink(0.18)
                    };
                    fill_rounded_rect(frame, content_x, row_y, (sidebar_width - 6.0) * length, 3.0, 1.5, color);
                    row_y += 7.0;
                }
                let grid_x = content_x + sidebar_width + 6.0;
                let (tile_width, tile_height, gap) = (12.0, 9.0, 6.0);
                let columns = ((content_x + content_width - grid_x + gap) / (tile_width + gap))
                    .floor()
                    .max(0.0) as usize;
                let rows = ((content_height + gap) / (tile_height + gap + 5.0)).floor().max(0.0) as usize;
                let folder = Color::from_rgb8(0x62, 0xa0, 0xea);
                for row_index in 0..rows {
                    for column_index in 0..columns {
                        let tile_x = grid_x + column_index as f32 * (tile_width + gap);
                        let tile_y = content_y + row_index as f32 * (tile_height + gap + 5.0);
                        fill_rounded_rect(
                            frame,
                            tile_x,
                            tile_y + 1.5,
                            tile_width * 0.45,
                            3.0,
                            1.0,
                            color_with_alpha(folder, 0.8),
                        );
                        fill_rounded_rect(frame, tile_x, tile_y + 3.0, tile_width, tile_height - 2.0, 2.0, folder);
                        fill_rounded_rect(
                            frame,
                            tile_x + 1.0,
                            tile_y + tile_height + 3.0,
                            tile_width - 2.0,
                            2.0,
                            1.0,
                            self.ink(0.16),
                        );
                    }
                }
            }
            Pane::Editor => {
                // Title block, then a paragraph / Bloque de título y luego un párrafo
                if fits(content_y, 5.0) {
                    fill_rounded_rect(
                        frame,
                        content_x,
                        content_y,
                        content_width * 0.45,
                        5.0,
                        2.5,
                        self.ink(0.45),
                    );
                }
                let mut row_y = content_y + 12.0;
                for length in [0.95, 0.88, 0.92, 0.6, 0.0, 0.9, 0.75] {
                    if !fits(row_y, 3.0) {
                        break;
                    }
                    if length > 0.0 {
                        fill_rounded_rect(
                            frame,
                            content_x,
                            row_y,
                            content_width * length,
                            3.0,
                            1.5,
                            self.ink(0.14),
                        );
                    }
                    row_y += 6.5;
                }
            }
        }
    }
}

impl canvas::Program<Message> for WindowPreview {
    type State = ();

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

        // A 16:10 miniature screen in a white frame / Una pantalla en miniatura 16:10 con marco blanco
        let screen_height = size.height - 22.0;
        let screen_width = (screen_height * 1.6).min(size.width - 22.0);
        let (screen_x, screen_y) = (
            (size.width - screen_width) / 2.0,
            (size.height - screen_height) / 2.0 - 2.0,
        );

        // Wallpaper: gradient plus two soft glows / Fondo: degradado y dos brillos suaves
        let (top, bottom, glow_a, glow_b) = if self.dark {
            (
                Color::from_rgb8(0x1b, 0x23, 0x3d),
                Color::from_rgb8(0x3d, 0x2a, 0x55),
                Color::from_rgb8(0x5b, 0x4b, 0xc4),
                Color::from_rgb8(0x2f, 0x7f, 0xa8),
            )
        } else {
            (
                Color::from_rgb8(0x9c, 0xc2, 0xf2),
                Color::from_rgb8(0xe6, 0xc3, 0xe8),
                Color::from_rgb8(0xff, 0xe0, 0xb8),
                Color::from_rgb8(0xb8, 0xe6, 0xf0),
            )
        };
        let screen = canvas::Path::rounded_rectangle(
            Point::new(screen_x, screen_y),
            Size::new(screen_width, screen_height),
            10.0.into(),
        );
        // White frame around the screen / Marco blanco alrededor de la pantalla
        let frame_width = 4.0;
        // Fills, not strokes: thin strokes break on curves / Rellenos, no trazos: los trazos finos se cortan en las curvas
        let outline = frame_width + 1.0;
        fill_rounded_rect(
            &mut frame,
            screen_x - outline,
            screen_y - outline,
            screen_width + 2.0 * outline,
            screen_height + 2.0 * outline,
            10.0 + outline,
            color_with_alpha(Color::BLACK, 0.08),
        );
        fill_rounded_rect(
            &mut frame,
            screen_x - frame_width,
            screen_y - frame_width,
            screen_width + 2.0 * frame_width,
            screen_height + 2.0 * frame_width,
            10.0 + frame_width,
            Color::WHITE,
        );
        frame.fill(
            &screen,
            canvas::Gradient::Linear(
                canvas::gradient::Linear::new(
                    Point::new(screen_x, screen_y),
                    Point::new(screen_x + screen_width, screen_y + screen_height),
                )
                .add_stop(0.0, top)
                .add_stop(1.0, bottom),
            ),
        );
        for (glow_x, glow_y, radius, color) in [(0.22, 0.75, 0.32, glow_a), (0.8, 0.3, 0.28, glow_b)] {
            // Glow stays inside the screen / El brillo no sale de la pantalla
            let center = Point::new(screen_x + screen_width * glow_x, screen_y + screen_height * glow_y);
            let room = (center.x - screen_x)
                .min(screen_x + screen_width - center.x)
                .min(center.y - screen_y)
                .min(screen_y + screen_height - center.y)
                - 1.0;
            let radius = (screen_height * radius).min(room);
            for step in 0..6 {
                let shrink = 1.0 - step as f32 / 6.0;
                let circle = canvas::Path::circle(center, radius * shrink);
                frame.fill(&circle, color_with_alpha(color, 0.07));
            }
        }

        // Top bar / Barra superior
        let outer_gap = (self.gaps_out * PREVIEW_SCALE).clamp(2.0, 18.0);
        let bar_height = 9.0;
        let (bar_x, bar_y, bar_width) = (
            screen_x + outer_gap.max(4.0),
            screen_y + 4.0,
            screen_width - 2.0 * outer_gap.max(4.0),
        );
        let bar_bg = if self.dark {
            color_with_alpha(Color::BLACK, 0.35)
        } else {
            color_with_alpha(Color::WHITE, 0.45)
        };
        let bar_ink = if self.dark {
            color_with_alpha(Color::WHITE, 0.75)
        } else {
            color_with_alpha(Color::BLACK, 0.55)
        };
        fill_rounded_rect(
            &mut frame,
            bar_x,
            bar_y,
            bar_width,
            bar_height,
            bar_height / 2.0,
            bar_bg,
        );
        fill_rounded_rect(&mut frame, bar_x + 5.0, bar_y + 3.0, 8.0, 3.0, 1.5, bar_ink);
        for index in 0..3 {
            fill_rounded_rect(
                &mut frame,
                bar_x + 16.0 + index as f32 * 6.0,
                bar_y + 3.0,
                3.0,
                3.0,
                1.5,
                color_with_alpha(bar_ink, 0.45),
            );
        }
        fill_rounded_rect(
            &mut frame,
            bar_x + bar_width / 2.0 - 10.0,
            bar_y + 3.0,
            20.0,
            3.0,
            1.5,
            bar_ink,
        );
        fill_rounded_rect(
            &mut frame,
            bar_x + bar_width - 21.0,
            bar_y + 3.0,
            16.0,
            3.0,
            1.5,
            color_with_alpha(bar_ink, 0.6),
        );

        // Windows: dwindle-like split under the bar / Ventanas: reparto tipo dwindle bajo la barra
        let gap = (self.gaps_in * 2.0 * PREVIEW_SCALE).clamp(1.0, 14.0);
        let border = if self.border > 0.0 {
            (self.border * PREVIEW_SCALE).max(1.0)
        } else {
            0.0
        };
        let radius = self.rounding * PREVIEW_SCALE;
        let (area_x, area_y) = (screen_x + outer_gap, bar_y + bar_height + outer_gap);
        let (area_width, area_height) = (
            screen_width - 2.0 * outer_gap,
            screen_y + screen_height - outer_gap - area_y,
        );
        let left_width = (area_width - gap) * 0.55;
        let right_width = area_width - gap - left_width;
        let half_height = (area_height - gap) / 2.0;
        let windows = [
            (area_x, area_y, left_width, area_height, true, Pane::Terminal),
            (
                area_x + left_width + gap,
                area_y,
                right_width,
                half_height,
                false,
                Pane::Files,
            ),
            (
                area_x + left_width + gap,
                area_y + half_height + gap,
                right_width,
                half_height,
                false,
                Pane::Editor,
            ),
        ];

        for (x, y, window_width, window_height, focused, pane) in windows {
            let corner_radius = radius.min(window_width.min(window_height) / 2.0);

            if self.shadow {
                // Shadow never wider than the margin / La sombra nunca supera el margen
                let max_grow = (outer_gap - 2.0).max(0.0);
                for index in 1..=5 {
                    let grow = (index as f32 * 1.6).min(max_grow);
                    if grow <= 0.0 {
                        break;
                    }
                    fill_rounded_rect(
                        &mut frame,
                        x - grow,
                        y - grow + grow.min(2.0),
                        window_width + 2.0 * grow,
                        window_height + 2.0 * grow - grow.min(2.0),
                        corner_radius + grow,
                        color_with_alpha(Color::BLACK, 0.035),
                    );
                }
            }

            // Border is a bigger fill under the window / El borde es un relleno mayor bajo la ventana
            if border > 0.0 {
                let (colors, angle) = if focused {
                    (&self.active, self.angles[0])
                } else {
                    (&self.inactive, self.angles[1])
                };
                let edge = canvas::Path::rounded_rectangle(
                    Point::new(x - border, y - border),
                    Size::new(window_width + 2.0 * border, window_height + 2.0 * border),
                    (corner_radius + border).into(),
                );
                if colors.len() == 1 {
                    frame.fill(&edge, colors[0]);
                } else {
                    // Gradient along the chosen angle / Degradado según el ángulo elegido
                    let (sin, cos) = angle.to_radians().sin_cos();
                    let center = Point::new(x + window_width / 2.0, y + window_height / 2.0);
                    let reach = (window_width.abs() * cos.abs() + window_height.abs() * sin.abs()) / 2.0;
                    let mut gradient = canvas::gradient::Linear::new(
                        Point::new(center.x - cos * reach, center.y + sin * reach),
                        Point::new(center.x + cos * reach, center.y - sin * reach),
                    );
                    let last = (colors.len() - 1) as f32;
                    for (shrink, color) in colors.iter().enumerate() {
                        gradient = gradient.add_stop(shrink as f32 / last, *color);
                    }
                    frame.fill(&edge, canvas::Gradient::Linear(gradient));
                }
            }

            let background = match pane {
                Pane::Terminal => Color::from_rgb8(0x1e, 0x1e, 0x2a),
                _ => self.surface(),
            };
            fill_rounded_rect(&mut frame, x, y, window_width, window_height, corner_radius, background);
            self.pane(
                &mut frame,
                pane,
                Rectangle {
                    x,
                    y,
                    width: window_width,
                    height: window_height,
                },
                corner_radius,
            );

            if self.dim && !focused {
                fill_rounded_rect(
                    &mut frame,
                    x,
                    y,
                    window_width,
                    window_height,
                    corner_radius,
                    color_with_alpha(Color::BLACK, 0.06),
                );
            }
        }

        vec![frame.into_geometry()]
    }
}
