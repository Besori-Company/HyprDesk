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
    Volume,
    VolumeOff,
    Mic,
    Search,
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
            Icon::Volume => include_bytes!("../../assets/icons/volume.svg"),
            Icon::VolumeOff => include_bytes!("../../assets/icons/volume-off.svg"),
            Icon::Mic => include_bytes!("../../assets/icons/mic.svg"),
            Icon::Search => include_bytes!("../../assets/icons/search.svg"),
            Icon::Image => include_bytes!("../../assets/icons/image.svg"),
            Icon::Info => include_bytes!("../../assets/icons/info.svg"),
        }
    }
}

// ── Page layout / Estructura de página ───────────────────────

// Max content width, centered on big screens / Ancho máximo del contenido, centrado en pantallas grandes
pub const CONTENT_MAX_WIDTH: f32 = 860.0;

pub const SIDEBAR_WIDTH: f32 = 220.0;
// Rows stack below this / Las filas se apilan por debajo
const NARROW_BELOW: f32 = 620.0;
// Page and row padding / Margen de página y fila
const ROW_SIDES: f32 = 68.0 + 32.0;

// Page area width / Ancho de la zona de páginas
static CONTENT_WIDTH: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

pub fn set_window_width(width: f32) {
    let content = (width - SIDEBAR_WIDTH - 1.0).max(0.0) as u32;
    CONTENT_WIDTH.store(content, std::sync::atomic::Ordering::Relaxed);
}

pub fn content_width() -> f32 {
    (CONTENT_WIDTH.load(std::sync::atomic::Ordering::Relaxed) as f32).min(CONTENT_MAX_WIDTH)
}

pub fn narrow() -> bool {
    content_width() < NARROW_BELOW
}

pub fn control_room() -> f32 {
    (content_width() - ROW_SIDES).max(120.0)
}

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
    labeled_row(icon, title.into(), subtitle.map(Into::into), icon_color, trailing, true)
}

// Control always on the right / Control siempre a la derecha
pub fn info_row_compact<'a, Message: 'a>(
    icon: Icon,
    title: impl Into<String>,
    subtitle: Option<impl Into<String>>,
    icon_color: Color,
    trailing: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    labeled_row(
        icon,
        title.into(),
        subtitle.map(Into::into),
        icon_color,
        trailing,
        false,
    )
}

fn labeled_row<'a, Message: 'a>(
    icon: Icon,
    title: String,
    subtitle: Option<String>,
    icon_color: Color,
    trailing: Option<Element<'a, Message>>,
    can_stack: bool,
) -> Element<'a, Message> {
    let mut title_row: Vec<Element<_>> = Vec::new();

    // Only warnings show an icon / Solo los avisos llevan icono
    if matches!(icon, Icon::Warning) {
        title_row.push(icon_svg(icon, 16.0, icon_color));
    }
    title_row.push(
        text(title)
            .size(14)
            .color(TEXT)
            .font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..NUNITO
            })
            .into(),
    );
    if let Some(sub) = subtitle {
        title_row.push(info_tip(sub));
    }

    let title = row(title_row).spacing(8).align_y(Alignment::Center).width(Length::Fill);

    if can_stack
        && narrow()
        && let Some(control) = trailing
    {
        return container(column![title, control].spacing(10))
            .padding(padding(12.0, 16.0, 12.0, 16.0))
            .width(Length::Fill)
            .into();
    }

    let mut items: Vec<Element<_>> = vec![title.into()];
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

// The index tells cut labels apart / El índice distingue las etiquetas cortadas
#[derive(Clone, PartialEq, Eq)]
struct DropdownItem {
    index: usize,
    label: String,
}

impl std::fmt::Display for DropdownItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

const DROPDOWN_TEXT: f32 = 14.0;

// pick_list cannot turn wrapping off / pick_list no permite quitar el salto de línea
fn fit_label(label: &str, width: f32) -> String {
    let room = ((width - 40.0) / (DROPDOWN_TEXT * 0.52)).max(4.0) as usize;
    if label.chars().count() <= room {
        return label.to_string();
    }
    let cut: String = label.chars().take(room - 1).collect();
    format!("{}…", cut.trim_end())
}

pub fn dropdown<'a, Message: Clone + 'a>(
    labels: Vec<String>,
    selected: Option<usize>,
    width: f32,
    on_select: impl Fn(usize) -> Message + 'a,
) -> Element<'a, Message> {
    let width = width.min(control_room());
    let items: Vec<DropdownItem> = labels
        .iter()
        .enumerate()
        .map(|(index, label)| DropdownItem {
            index,
            label: fit_label(label, width),
        })
        .collect();
    let current = selected.and_then(|index| items.get(index).cloned());
    iced::widget::pick_list(items, current, move |chosen: DropdownItem| on_select(chosen.index))
        .width(width)
        .text_size(DROPDOWN_TEXT)
        .style(pick_list_style)
        .menu_style(menu_style)
        .into()
}

pub fn icon_button<'a, Message: Clone + 'a>(icon: Icon, color: Color, on_press: Message) -> Element<'a, Message> {
    button(
        container(icon_svg(icon, 16.0, color))
            .width(30)
            .height(30)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .padding(0)
    .style(|_, status| button::Style {
        background: Some(iced::Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => color_with_alpha(TEXT, 0.08),
            _ => color_with_alpha(TEXT, 0.04),
        })),
        border: iced::Border {
            radius: 15.0.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .on_press(on_press)
    .into()
}
