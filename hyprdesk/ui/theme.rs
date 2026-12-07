// Theme: colors, font and widget styles.
// Tema: colores, fuente y estilos de widgets.

use iced::{Border, Color, widget::container};

// ── Font / Fuente ─────────────────────────────────────────────

pub const NUNITO: iced::Font = iced::Font::with_name("Nunito");

// ── Palette / Paleta ─────────────────────────────────────────

pub const BACKGROUND: Color = Color {
    r: 0.969,
    g: 0.969,
    b: 0.973,
    a: 1.0,
}; // #F7F7F8
pub const CARD: Color = Color::WHITE;
pub const SIDEBAR: Color = Color {
    r: 0.929,
    g: 0.929,
    b: 0.937,
    a: 1.0,
}; // #EDEDEF
pub const ACCENT: Color = Color {
    r: 0.239,
    g: 0.435,
    b: 0.714,
    a: 1.0,
}; // #3D6FB6, the app blue / el azul de la app
pub const AMBER: Color = Color {
    r: 0.910,
    g: 0.639,
    b: 0.200,
    a: 1.0,
}; // #E8A333
pub const SUCCESS: Color = Color {
    r: 0.180,
    g: 0.800,
    b: 0.443,
    a: 1.0,
};
pub const TEXT: Color = Color {
    r: 0.102,
    g: 0.102,
    b: 0.102,
    a: 1.0,
};
pub const SUBTEXT: Color = Color {
    r: 0.420,
    g: 0.420,
    b: 0.440,
    a: 1.0,
};
pub const BORDER: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.07,
};
pub const SEPARATOR: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.06,
};

// ── Helpers / Utilidades ─────────────────────────────────────

pub fn color_with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

// Padding as top, right, bottom, left / Padding como arriba, derecha, abajo, izquierda
pub fn padding(top: f32, right: f32, bottom: f32, left: f32) -> iced::Padding {
    iced::Padding {
        top,
        right,
        bottom,
        left,
    }
}

// ── Container styles / Estilos de contenedor ─────────────────

pub fn card_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(CARD)),
        border: Border {
            color: Color::from_rgba8(0, 0, 0, 0.06),
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: iced::Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.04),
            offset: iced::Vector::new(0.0, 1.0),
            blur_radius: 3.0,
        },
        ..Default::default()
    }
}

// ── Button styles / Estilos de botón ─────────────────────────

pub fn primary_button_style(_theme: &iced::Theme, status: iced::widget::button::Status) -> iced::widget::button::Style {
    let background = match status {
        iced::widget::button::Status::Hovered => Color {
            r: 0.220,
            g: 0.220,
            b: 0.220,
            a: 1.0,
        },
        iced::widget::button::Status::Pressed => Color {
            r: 0.040,
            g: 0.040,
            b: 0.040,
            a: 1.0,
        },
        _ => Color {
            r: 0.102,
            g: 0.102,
            b: 0.102,
            a: 1.0,
        },
    };
    iced::widget::button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: Color::WHITE,
        border: Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn secondary_button_style(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    iced::widget::button::Style {
        background: Some(iced::Background::Color(match status {
            iced::widget::button::Status::Hovered => Color::from_rgba8(0, 0, 0, 0.10),
            iced::widget::button::Status::Pressed => Color::from_rgba8(0, 0, 0, 0.14),
            _ => Color::from_rgba8(0, 0, 0, 0.06),
        })),
        text_color: TEXT,
        border: Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn ghost_button_style(_theme: &iced::Theme, status: iced::widget::button::Status) -> iced::widget::button::Style {
    iced::widget::button::Style {
        background: Some(iced::Background::Color(match status {
            iced::widget::button::Status::Hovered => Color::from_rgba8(255, 255, 255, 0.12),
            iced::widget::button::Status::Pressed => Color::from_rgba8(255, 255, 255, 0.18),
            _ => Color::from_rgba8(255, 255, 255, 0.07),
        })),
        text_color: Color::from_rgba8(210, 210, 210, 1.0),
        border: iced::Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

// ── Toggler styles / Estilos de interruptor ──────────────────

pub fn toggler_style(
    color: Color,
) -> impl Fn(&iced::Theme, iced::widget::toggler::Status) -> iced::widget::toggler::Style {
    move |_, status| {
        let is_toggled = match status {
            iced::widget::toggler::Status::Active { is_toggled } => is_toggled,
            iced::widget::toggler::Status::Hovered { is_toggled } => is_toggled,
            iced::widget::toggler::Status::Disabled { .. } => false,
        };
        iced::widget::toggler::Style {
            background: if is_toggled {
                iced::Background::Color(color)
            } else {
                iced::Background::Color(Color::from_rgba8(0, 0, 0, 0.20))
            },
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            foreground: iced::Background::Color(Color::WHITE),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: None,
            border_radius: None,
            padding_ratio: 0.15,
        }
    }
}

// ── Slider styles / Estilos de deslizador ────────────────────

pub fn slider_style(
    color: Color,
) -> impl Fn(&iced::Theme, iced::widget::slider::Status) -> iced::widget::slider::Style {
    move |_, _| iced::widget::slider::Style {
        rail: iced::widget::slider::Rail {
            backgrounds: (
                iced::Background::Color(color),
                iced::Background::Color(Color::from_rgba8(0, 0, 0, 0.10)),
            ),
            width: 6.0,
            border: Border {
                radius: 3.0.into(),
                ..Default::default()
            },
        },
        handle: iced::widget::slider::Handle {
            shape: iced::widget::slider::HandleShape::Circle { radius: 9.0 },
            background: iced::Background::Color(Color::WHITE),
            border_width: 1.0,
            border_color: Color::from_rgba8(0, 0, 0, 0.18),
        },
    }
}

// Slider with only the handle, for a gradient track / Deslizador solo con tirador, para una pista con degradado
pub fn track_slider_style(
    color: Color,
) -> impl Fn(&iced::Theme, iced::widget::slider::Status) -> iced::widget::slider::Style {
    move |_, _| iced::widget::slider::Style {
        rail: iced::widget::slider::Rail {
            backgrounds: (
                iced::Background::Color(Color::TRANSPARENT),
                iced::Background::Color(Color::TRANSPARENT),
            ),
            width: 4.0,
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
        },
        handle: iced::widget::slider::Handle {
            shape: iced::widget::slider::HandleShape::Circle { radius: 8.0 },
            background: iced::Background::Color(color),
            border_width: 2.0,
            border_color: Color::WHITE,
        },
    }
}

// Full hue wheel / Rueda de matiz completa
pub const HUE_STOPS: &[(f32, Color)] = &[
    (
        0.0,
        Color {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        },
    ),
    (
        1.0 / 6.0,
        Color {
            r: 1.0,
            g: 1.0,
            b: 0.0,
            a: 1.0,
        },
    ),
    (
        2.0 / 6.0,
        Color {
            r: 0.0,
            g: 1.0,
            b: 0.0,
            a: 1.0,
        },
    ),
    (
        3.0 / 6.0,
        Color {
            r: 0.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        },
    ),
    (
        4.0 / 6.0,
        Color {
            r: 0.0,
            g: 0.0,
            b: 1.0,
            a: 1.0,
        },
    ),
    (
        5.0 / 6.0,
        Color {
            r: 1.0,
            g: 0.0,
            b: 1.0,
            a: 1.0,
        },
    ),
    (
        1.0,
        Color {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        },
    ),
];

pub fn gradient_track_style(stops: &'static [(f32, Color)]) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| {
        let mut gradient = iced::gradient::Linear::new(iced::Radians(std::f32::consts::FRAC_PI_2));
        for (offset, color) in stops {
            gradient = gradient.add_stop(*offset, *color);
        }
        container::Style {
            background: Some(iced::Background::Gradient(gradient.into())),
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

// ── Pick list styles / Estilos de lista desplegable ──────────

pub fn menu_style(_theme: &iced::Theme) -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: iced::Background::Color(CARD),
        border: iced::Border {
            color: Color::from_rgba8(0, 0, 0, 0.10),
            width: 1.0,
            radius: 10.0.into(),
        },
        text_color: TEXT,
        selected_text_color: TEXT,
        selected_background: iced::Background::Color(Color::from_rgba8(0, 0, 0, 0.06)),
        shadow: iced::Shadow {
            color: Color::from_rgba8(0, 0, 0, 0.12),
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
    }
}

pub fn pick_list_style(
    _theme: &iced::Theme,
    status: iced::widget::pick_list::Status,
) -> iced::widget::pick_list::Style {
    let fill = match status {
        iced::widget::pick_list::Status::Hovered | iced::widget::pick_list::Status::Opened { .. } => 0.09,
        _ => 0.05,
    };
    iced::widget::pick_list::Style {
        text_color: TEXT,
        background: iced::Background::Color(Color::from_rgba(0.0, 0.0, 0.0, fill)),
        placeholder_color: SUBTEXT,
        handle_color: SUBTEXT,
        border: iced::Border {
            radius: 8.0.into(),
            ..Default::default()
        },
    }
}

// ── Text input styles / Estilos de entrada de texto ──────────

pub fn input_style(_theme: &iced::Theme, status: iced::widget::text_input::Status) -> iced::widget::text_input::Style {
    iced::widget::text_input::Style {
        background: iced::Background::Color(Color::from_rgba8(0, 0, 0, 0.05)),
        border: Border {
            color: match status {
                iced::widget::text_input::Status::Focused { .. } => ACCENT,
                _ => Color::TRANSPARENT,
            },
            width: if matches!(status, iced::widget::text_input::Status::Focused { .. }) {
                2.0
            } else {
                0.0
            },
            radius: 8.0.into(),
        },
        placeholder: SUBTEXT,
        value: if matches!(status, iced::widget::text_input::Status::Disabled) { SUBTEXT } else { TEXT },
        selection: color_with_alpha(ACCENT, 0.3),
        icon: TEXT,
    }
}
