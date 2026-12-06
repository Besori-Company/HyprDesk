// Light/dark switch / Selector claro/oscuro

use iced::{
    Alignment, Color, Element,
    widget::{button, container, row, svg, text},
};

use super::Message;
use crate::i18n::t;
use crate::ui::theme::*;
use crate::ui::widgets::*;

pub(super) fn theme_choice_row<'a>(dark_mode: bool) -> Element<'a, Message> {
    container(
        row![
            theme_choice_button(
                Icon::Sun,
                t("choice_light"),
                !dark_mode,
                Message::DarkModeToggled(false)
            ),
            theme_choice_button(Icon::Moon, t("choice_dark"), dark_mode, Message::DarkModeToggled(true)),
        ]
        .spacing(2),
    )
    .padding(3)
    .style(|_| container::Style {
        background: Some(iced::Background::Color(color_with_alpha(TEXT, 0.06))),
        border: iced::Border {
            radius: 20.0.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}

fn theme_choice_button<'a>(icon: Icon, label: String, selected: bool, on_press: Message) -> Element<'a, Message> {
    let ink = if selected { TEXT } else { SUBTEXT };
    let icon_widget = svg(svg::Handle::from_memory(icon.bytes().to_vec()))
        .width(15)
        .height(15)
        .style(move |_, _| svg::Style { color: Some(ink) });

    button(
        row![
            icon_widget,
            text(label).size(13).color(ink).font(iced::Font {
                weight: if selected {
                    iced::font::Weight::ExtraBold
                } else {
                    iced::font::Weight::Semibold
                },
                ..NUNITO
            })
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .style(move |_, status| button::Style {
        background: Some(iced::Background::Color(if selected {
            CARD
        } else if matches!(status, button::Status::Hovered) {
            color_with_alpha(TEXT, 0.05)
        } else {
            Color::TRANSPARENT
        })),
        border: iced::Border {
            radius: 17.0.into(),
            ..Default::default()
        },
        shadow: if selected {
            iced::Shadow {
                color: Color::from_rgba8(0, 0, 0, 0.12),
                offset: iced::Vector::new(0.0, 1.0),
                blur_radius: 3.0,
            }
        } else {
            iced::Shadow::default()
        },
        text_color: ink,
        ..Default::default()
    })
    .padding(padding(6.0, 14.0, 6.0, 12.0))
    .on_press(on_press)
    .into()
}
