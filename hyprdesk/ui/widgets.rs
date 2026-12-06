// Reusable widgets: icons, rows, cards and buttons.
// Widgets reutilizables: iconos, filas, tarjetas y botones.

use iced::{
    Alignment, Color, Element, Length,
    widget::{button, column, container, row, svg, text},
};

use super::theme::*;

// ── Icon / Icono ─────────────────────────────────────────────

#[derive(Clone, Copy, Debug)]
pub enum Icon {
    Sun,
    Moon,
    Monitor,
    Eye,
    EyeOff,
    Person,
    Globe,
    Star,
    Check,
    Warning,
    Move,
    Rotate,
    Expand,
    Grid,
    Thermometer,
    Palette,
    Image,
    Info,
}

impl Icon {
    pub fn bytes(self) -> &'static [u8] {
        match self {
            Icon::Sun => include_bytes!("../../assets/icons/sun.svg"),
            Icon::Moon => include_bytes!("../../assets/icons/moon.svg"),
            Icon::Monitor => include_bytes!("../../assets/icons/monitor.svg"),
            Icon::Eye => include_bytes!("../../assets/icons/eye.svg"),
            Icon::EyeOff => include_bytes!("../../assets/icons/eye-off.svg"),
            Icon::Person => include_bytes!("../../assets/icons/person.svg"),
            Icon::Globe => include_bytes!("../../assets/icons/globe.svg"),
            Icon::Star => include_bytes!("../../assets/icons/star.svg"),
            Icon::Check => include_bytes!("../../assets/icons/check.svg"),
            Icon::Warning => include_bytes!("../../assets/icons/warning.svg"),
            Icon::Move => include_bytes!("../../assets/icons/move.svg"),
            Icon::Rotate => include_bytes!("../../assets/icons/rotate.svg"),
            Icon::Expand => include_bytes!("../../assets/icons/expand.svg"),
            Icon::Grid => include_bytes!("../../assets/icons/grid.svg"),
            Icon::Thermometer => include_bytes!("../../assets/icons/thermometer.svg"),
            Icon::Palette => include_bytes!("../../assets/icons/palette.svg"),
            Icon::Image => include_bytes!("../../assets/icons/image.svg"),
            Icon::Info => include_bytes!("../../assets/icons/info.svg"),
        }
    }
}

// ── Page layout / Estructura de página ───────────────────────

// Max content width, centered on big screens / Ancho máximo del contenido, centrado en pantallas grandes
pub const CONTENT_MAX_WIDTH: f32 = 860.0;

pub fn page_content<'a, Message: 'a>(children: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    container(
        column(children)
            .spacing(0)
            .padding(padding(30.0, 34.0, 30.0, 34.0))
            .align_x(Alignment::Start)
            .max_width(CONTENT_MAX_WIDTH),
    )
    .width(Length::Fill)
    .align_x(Alignment::Center)
    .into()
}

pub fn page_title<'a, Message: 'a>(label: impl Into<String>) -> Element<'a, Message> {
    container(
        text(label.into())
            .size(24)
            .font(iced::Font {
                weight: iced::font::Weight::ExtraBold,
                ..NUNITO
            })
            .color(TEXT),
    )
    .padding(padding(0.0, 0.0, 24.0, 0.0))
    .into()
}

// ── Card / Tarjeta ───────────────────────────────────────────

pub fn card<'a, Message: 'a>(
    section_title: Option<impl Into<String>>,
    children: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut outer: Vec<Element<_>> = Vec::new();

    if let Some(title) = section_title {
        outer.push(section_heading(title));
    }

    outer.push(
        container(column(children).spacing(0))
            .style(card_style)
            .padding(0)
            .width(Length::Fill)
            .into(),
    );

    column(outer).spacing(6).padding(padding(0.0, 0.0, 18.0, 0.0)).into()
}

// Title above a card / Título encima de una tarjeta
pub fn section_heading<'a, Message: 'a>(title: impl Into<String>) -> Element<'a, Message> {
    container(text(title.into()).size(14).color(TEXT).font(iced::Font {
        weight: iced::font::Weight::Bold,
        ..NUNITO
    }))
    .padding(padding(0.0, 0.0, 2.0, 2.0))
    .into()
}

pub fn card_separator<'a, Message: 'a>() -> Element<'a, Message> {
    container(iced::widget::rule::horizontal(1).style(|_| iced::widget::rule::Style {
        color: SEPARATOR,
        radius: 0.0.into(),
        fill_mode: iced::widget::rule::FillMode::Full,
        snap: false,
    }))
    .padding(padding(0.0, 16.0, 0.0, 16.0))
    .into()
}

// ── Row / Fila ───────────────────────────────────────────────

pub fn info_row<'a, Message: 'a>(
    icon: Icon,
    title: impl Into<String>,
    subtitle: Option<impl Into<String>>,
    icon_color: Color,
    trailing: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut title_row: Vec<Element<_>> = Vec::new();

    // Only warnings show an icon / Solo los avisos llevan icono
    if matches!(icon, Icon::Warning) {
        title_row.push(icon_svg(icon, 16.0, icon_color));
    }
    title_row.push(
        text(title.into())
            .size(14)
            .color(TEXT)
            .font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..NUNITO
            })
            .into(),
    );
    if let Some(sub) = subtitle {
        title_row.push(info_tip(sub.into()));
    }

    let mut items: Vec<Element<_>> = vec![
        row(title_row)
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into(),
    ];
    if let Some(control) = trailing {
        items.push(control);
    }

    container(row(items).spacing(12).align_y(Alignment::Center))
        .padding(padding(0.0, 16.0, 0.0, 16.0))
        .height(54)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
}

pub fn icon_svg<'a, Message: 'a>(icon: Icon, size: f32, color: Color) -> Element<'a, Message> {
    svg(svg::Handle::from_memory(icon.bytes().to_vec()))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

// ⓘ icon with the description on hover / Icono ⓘ con la descripción al pasar el ratón
pub fn info_tip<'a, Message: 'a>(description: String) -> Element<'a, Message> {
    iced::widget::tooltip(
        container(icon_svg(Icon::Info, 14.0, color_with_alpha(SUBTEXT, 0.8))).padding(2),
        container(text(description).size(12).color(Color::WHITE))
            .max_width(280)
            .padding(padding(6.0, 10.0, 6.0, 10.0))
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

// ── Slider / Deslizador ──────────────────────────────────────

// Slider for the row above, no separator between / Deslizador de la fila de encima, sin separador
pub fn slider_row<'a, Message: 'a>(slider: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(slider.into())
        .padding(padding(0.0, 16.0, 16.0, 16.0))
        .width(Length::Fill)
        .into()
}

// Slider over a gradient track, use with `track_slider_style` / Deslizador sobre un degradado, usar con `track_slider_style`
pub fn gradient_slider<'a, Message: 'a>(
    slider: impl Into<Element<'a, Message>>,
    stops: &'static [(f32, Color)],
) -> Element<'a, Message> {
    let track = container(
        container(text(""))
            .width(Length::Fill)
            .height(4)
            .style(gradient_track_style(stops)),
    )
    .width(Length::Fill)
    .height(16)
    .align_y(Alignment::Center);

    iced::widget::stack![track, slider.into()].width(Length::Fill).into()
}

// ── Badge / Etiqueta ─────────────────────────────────────────

pub fn value_badge<'a, Message: 'a>(value: impl Into<String>, _color: Color) -> Element<'a, Message> {
    text(value.into())
        .size(14)
        .color(SUBTEXT)
        .font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..NUNITO
        })
        .into()
}

pub fn chip_label<'a, Message: 'a>(label: impl Into<String>, color: Color) -> Element<'a, Message> {
    row![
        icon_svg(Icon::Check, 14.0, color),
        text(label.into()).size(13).color(color).font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..NUNITO
        }),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

// ── Buttons / Botones ────────────────────────────────────────

pub fn primary_button<'a, Message: Clone + 'a>(label: impl Into<String>, on_press: Message) -> Element<'a, Message> {
    button(text(label.into()).size(13).font(iced::Font {
        weight: iced::font::Weight::ExtraBold,
        ..NUNITO
    }))
    .style(primary_button_style)
    .padding(padding(8.0, 14.0, 8.0, 14.0))
    .on_press(on_press)
    .into()
}

pub fn secondary_button<'a, Message: Clone + 'a>(label: impl Into<String>, on_press: Message) -> Element<'a, Message> {
    button(text(label.into()).size(13).font(iced::Font {
        weight: iced::font::Weight::Semibold,
        ..NUNITO
    }))
    .style(secondary_button_style)
    .padding(padding(8.0, 14.0, 8.0, 14.0))
    .on_press(on_press)
    .into()
}

pub fn ghost_button<'a, Message: Clone + 'a>(label: impl Into<String>, on_press: Message) -> Element<'a, Message> {
    button(text(label.into()).size(13).font(iced::Font {
        weight: iced::font::Weight::Semibold,
        ..NUNITO
    }))
    .style(ghost_button_style)
    .padding(padding(8.0, 14.0, 8.0, 14.0))
    .on_press(on_press)
    .into()
}
