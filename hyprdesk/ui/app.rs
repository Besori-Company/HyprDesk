// App shell: navigation, sidebar, toast and the shared keep/revert bar.
// Each page owns its state and messages; this file only routes between them.
// Estructura de la app: navegación, barra lateral, aviso y la barra común de mantener/revertir.
// Cada página tiene su propio estado y mensajes; este fichero solo los reparte.

use std::time::Duration;

use iced::widget::{button, column, container, image, row, rule, scrollable, space, svg, text};
use iced::{self, Alignment, Color, Element, Length, Subscription, Task, Theme};

use crate::backend::common::{autostart, hyprland};
use crate::config;
use crate::i18n::t;
use crate::ui::pages::{appearance, brightness, monitors, opacity, profile};
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Brightness,
    Monitors,
    Opacity,
    Appearance,
    Profile,
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    ClearToast,
    // Every second: countdown and wallpaper colors / Cada segundo: cuenta atrás y colores del fondo
    ConfirmTick,
    ConfirmKeep,
    ConfirmRevert,
    UpdateChecked(Option<String>),
    OpenUpdateLink,
    DismissUpdate,

    Brightness(brightness::Message),
    Monitors(monitors::Message),
    Opacity(opacity::Message),
    Appearance(appearance::Message),
    Profile(profile::Message),
}

pub struct App {
    page: Page,
    shared: Shared,
    logo: image::Handle,
    update_available: Option<String>,

    brightness: brightness::Brightness,
    monitors: monitors::Monitors,
    opacity: opacity::Opacity,
    appearance: appearance::Appearance,
    profile: profile::Profile,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let config = config::load_config();
        crate::i18n::set_language(&config.app_lang);

        // Migrate 1.0.x leftovers before anything writes / Migra los restos de 1.0.x antes de escribir nada
        let migration = hyprland::migration::on_startup();

        // Keep the startup script up to date / Mantener el script de arranque al día
        autostart::setup_autostart(&config);

        let mut shared = Shared::new(config);
        if let Some(report) = migration {
            shared.toast(
                t("toast_config_migrated")
                    .replace("{n}", &report.moved.to_string())
                    .replace("{path}", &report.backup.display().to_string()),
            );
        }

        let app = App {
            page: Page::Brightness,
            logo: image::Handle::from_bytes(include_bytes!("../../assets/icons/hyprdesk-ico.png").to_vec()),
            update_available: None,
            brightness: brightness::Brightness::new(&shared.config),
            monitors: monitors::Monitors::new(),
            opacity: opacity::Opacity::new(),
            appearance: appearance::Appearance::new(&mut shared),
            profile: profile::Profile::new(),
            shared,
        };

        let update_check = Task::perform(
            crate::backend::common::update::check_latest_version(),
            Message::UpdateChecked,
        );
        (app, update_check)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let shared = &mut self.shared;
        match message {
            Message::Navigate(page) => self.page = page,
            Message::ClearToast => shared.toast = None,
            Message::ConfirmTick => {
                self.appearance.poll_wallpaper(shared);
                if let Some(seconds) = &mut shared.confirm_seconds_left {
                    *seconds = seconds.saturating_sub(1);
                    if *seconds == 0 {
                        return self.update(Message::ConfirmRevert);
                    }
                }
            }
            Message::ConfirmKeep => {
                self.monitors.keep(shared);
                self.brightness.keep();
                self.opacity.keep();
                self.appearance.keep();
                shared.confirm_seconds_left = None;
            }
            Message::ConfirmRevert => {
                self.brightness.revert(shared);
                self.opacity.revert(shared);
                self.appearance.revert();
                self.monitors.revert(shared);
                shared.refresh_conflicts();
                shared.confirm_seconds_left = None;
            }
            Message::UpdateChecked(version) => self.update_available = version,
            Message::OpenUpdateLink => crate::backend::common::update::open_releases_page(),
            Message::DismissUpdate => self.update_available = None,

            Message::Brightness(message) => {
                return self.brightness.update(message, shared).map(Message::Brightness);
            }
            Message::Monitors(message) => {
                return self.monitors.update(message, shared).map(Message::Monitors);
            }
            Message::Opacity(message) => {
                return self.opacity.update(message, shared).map(Message::Opacity);
            }
            Message::Appearance(message) => {
                return self.appearance.update(message, shared).map(Message::Appearance);
            }
            Message::Profile(message) => {
                return self.profile.update(message, shared).map(Message::Profile);
            }
        }
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = Vec::new();
        if self.shared.toast.is_some() {
            subscriptions.push(iced::time::every(Duration::from_secs(3)).map(|_| Message::ClearToast));
        }
        // Also follows the wallpaper colors / También sigue los colores del fondo
        let counting_down = self.shared.confirm_seconds_left.is_some_and(|seconds| seconds > 0);
        if counting_down || self.shared.config.dynamic_border_color {
            subscriptions.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::ConfirmTick));
        }
        Subscription::batch(subscriptions)
    }

    // Text of the keep/revert bar: the change, or "changes" if several / Texto de la barra: el cambio, o "cambios" si hay varios
    fn confirm_label(&self) -> String {
        let mut pending = self.monitors.pending_labels();
        pending.extend(self.brightness.pending_labels());
        pending.extend(self.opacity.pending_labels());
        pending.extend(self.appearance.pending_labels());
        if pending.len() == 1 {
            pending.remove(0)
        } else {
            t("confirm_pending")
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let page: Element<_> = match self.page {
            Page::Brightness => self.brightness.view().map(Message::Brightness),
            Page::Monitors => self.monitors.view(&self.shared).map(Message::Monitors),
            Page::Opacity => self.opacity.view(&self.shared).map(Message::Opacity),
            Page::Appearance => self.appearance.view(&self.shared).map(Message::Appearance),
            Page::Profile => self.profile.view().map(Message::Profile),
        };
        let content = scrollable(page).width(Length::Fill).height(Length::Fill);

        let main_row = row![
            self.sidebar(),
            rule::vertical(1).style(|_| rule::Style {
                color: Color::from_rgba8(0, 0, 0, 0.078),
                radius: 0.0.into(),
                fill_mode: rule::FillMode::Full,
                snap: false,
            }),
            container(content).width(Length::Fill).height(Length::Fill),
        ]
        .height(Length::Fill);

        let base: Element<_> = container(main_row)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(iced::Background::Color(BACKGROUND)),
                ..Default::default()
            })
            .into();

        // One keep/revert bar for every page / Una sola barra mantener/revertir para todas las páginas
        let confirm_overlay: Option<Element<_>> = self.shared.confirm_seconds_left.map(|seconds| {
            self.value_confirm_overlay(
                &self.confirm_label(),
                seconds,
                Message::ConfirmKeep,
                Message::ConfirmRevert,
            )
        });

        let toast_overlay: Option<Element<_>> =
            self.shared
                .toast
                .as_ref()
                .filter(|_| confirm_overlay.is_none())
                .map(|message| {
                    let toast = container(text(message).size(13).color(Color::WHITE))
                        .style(|_| container::Style {
                            background: Some(iced::Background::Color(Color::from_rgba8(30, 30, 30, 0.902))),
                            border: iced::Border {
                                radius: 8.0.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        })
                        .padding(padding(8.0, 16.0, 8.0, 16.0));

                    container(toast)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_x(iced::alignment::Horizontal::Center)
                        .align_y(iced::alignment::Vertical::Bottom)
                        .padding(padding(0.0, 0.0, 24.0, 0.0))
                        .into()
                });

        let crop_overlay = self.profile.crop_view().map(|view| view.map(Message::Profile));

        let empty = || -> Element<'_, Message> { iced::widget::Space::new().into() };
        iced::widget::stack([
            base,
            confirm_overlay.unwrap_or_else(empty),
            toast_overlay.unwrap_or_else(empty),
            crop_overlay.unwrap_or_else(empty),
        ])
        .into()
    }

    // ── Keep/revert bar / Barra mantener/revertir ──

    fn value_confirm_overlay(
        &self,
        label: &str,
        seconds_left: u32,
        keep: Message,
        revert: Message,
    ) -> Element<'_, Message> {
        use widgets::{ghost_button, primary_button};

        let content = container(
            row![
                text(format!("{label} — {}s", seconds_left))
                    .size(13)
                    .color(Color::WHITE)
                    .width(Length::Fill),
                ghost_button(t("btn_revert"), revert),
                primary_button(t("btn_keep"), keep),
            ]
            .spacing(10)
            .align_y(iced::Alignment::Center),
        )
        .style(|_| container::Style {
            background: Some(iced::Background::Color(Color::from_rgba8(30, 30, 30, 0.941))),
            border: iced::Border {
                radius: 10.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .padding(padding(10.0, 16.0, 10.0, 16.0))
        .width(500);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Bottom)
            .padding(padding(0.0, 0.0, 24.0, 0.0))
            .into()
    }

    // ── Sidebar / Barra lateral ──────────────────────────────

    fn sidebar(&self) -> Element<'_, Message> {
        use widgets::Icon;

        let items: Vec<(Icon, String, Page)> = vec![
            (Icon::Sun, t("nav_brightness"), Page::Brightness),
            (Icon::Monitor, t("nav_monitors"), Page::Monitors),
            (Icon::Eye, t("nav_opacity"), Page::Opacity),
            (Icon::Palette, t("nav_appearance"), Page::Appearance),
            (Icon::Person, t("nav_profile"), Page::Profile),
        ];

        // Brand / Marca
        let brand = container(
            row![
                image(self.logo.clone()).width(35).height(35),
                text("HyprDesk")
                    .size(17)
                    .font(iced::Font {
                        weight: iced::font::Weight::ExtraBold,
                        ..NUNITO
                    })
                    .color(TEXT),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding(padding(20.0, 16.0, 16.0, 16.0))
        .width(Length::Fill);

        let nav_items: Vec<Element<_>> = items
            .into_iter()
            .map(|(icon, label, page)| {
                let active = self.page == page;
                let target_page = page;
                let text_color = TEXT;
                let icon_bytes = icon.bytes().to_vec();
                // Solid icon only for the active page / Icono relleno solo en la página activa
                let (tile_bg, glyph) = if active {
                    (AMBER, Color::WHITE)
                } else {
                    (color_with_alpha(ACCENT, 0.12), ACCENT)
                };

                button(
                    sunken_pill(active, row![
                        container(
                            svg(svg::Handle::from_memory(icon_bytes))
                                .width(14)
                                .height(14)
                                .style(move |_, _| svg::Style { color: Some(glyph) })
                        )
                        .width(28)
                        .height(28)
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(move |_| container::Style {
                            background: Some(iced::Background::Color(tile_bg)),
                            border: iced::Border {
                                radius: 14.0.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        }),
                        text(label).size(14).color(text_color).font(iced::Font {
                            weight: if active {
                                iced::font::Weight::ExtraBold
                            } else {
                                iced::font::Weight::Semibold
                            },
                            ..NUNITO
                        }),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center)
                    .into()),
                )
                .width(Length::Fill)
                .padding(0)
                .style(move |_, status| button::Style {
                    background: Some(iced::Background::Color(
                        if !active && matches!(status, button::Status::Hovered) {
                            color_with_alpha(TEXT, 0.05)
                        } else {
                            Color::TRANSPARENT
                        },
                    )),
                    border: iced::Border {
                        radius: 20.0.into(),
                        ..Default::default()
                    },
                    text_color,
                    ..Default::default()
                })
                .on_press(Message::Navigate(target_page))
                .into()
            })
            .collect();

        let nav_col = column(nav_items).spacing(6).padding(padding(8.0, 8.0, 8.0, 8.0));

        let footer_col: Vec<Element<_>> = vec![
            text(concat!("v", env!("CARGO_PKG_VERSION")))
                .size(10)
                .color(SUBTEXT)
                .font(NUNITO)
                .into(),
            text("by Besori").size(11).color(SUBTEXT).font(NUNITO).into(),
        ];

        let footer = container(column(footer_col).spacing(4))
            .padding(padding(0.0, 0.0, 16.0, 20.0))
            .width(Length::Fill);

        let mut sidebar_col: Vec<Element<_>> = vec![brand.into(), nav_col.into(), space::vertical().into()];

        // Update notice / Aviso de actualización
        if let Some(ref version) = self.update_available {
            let label = t("update_available").replace("{}", version);
            let open_btn = button(
                container(
                    text(label)
                        .size(12)
                        .wrapping(iced::widget::text::Wrapping::None)
                        .font(iced::Font {
                            weight: iced::font::Weight::ExtraBold,
                            ..NUNITO
                        }),
                )
                .width(Length::Fill)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(padding(8.0, 10.0, 8.0, 10.0))
            .style(primary_button_style)
            .on_press(Message::OpenUpdateLink);

            let dismiss_btn = button(
                container(text("×").size(16).color(SUBTEXT).font(NUNITO))
                    .width(24)
                    .height(24)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .padding(0)
            .style(|_: &Theme, status: button::Status| button::Style {
                background: Some(iced::Background::Color(match status {
                    button::Status::Hovered | button::Status::Pressed => color_with_alpha(TEXT, 0.08),
                    _ => Color::TRANSPARENT,
                })),
                border: iced::Border {
                    radius: 14.0.into(),
                    ..Default::default()
                },
                text_color: TEXT,
                ..Default::default()
            })
            .on_press(Message::DismissUpdate);

            sidebar_col.push(
                container(row![open_btn, dismiss_btn].spacing(2).align_y(Alignment::Center))
                    .padding(padding(0.0, 6.0, 12.0, 10.0))
                    .width(Length::Fill)
                    .into(),
            );
        }

        sidebar_col.push(footer.into());

        container(column(sidebar_col).spacing(0))
            .width(200)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(iced::Background::Color(SIDEBAR)),
                ..Default::default()
            })
            .into()
    }

    // ── Theme / Tema ─────────────────────────────────────────

    pub fn theme(&self) -> Theme {
        Theme::custom(
            String::from("HyprDesk"),
            iced::theme::Palette {
                background: BACKGROUND,
                text: TEXT,
                primary: ACCENT,
                success: SUCCESS,
                warning: iced::Color::from_rgb8(0xF3, 0x9C, 0x12),
                danger: iced::Color::from_rgb8(0xE7, 0x4C, 0x3C),
            },
        )
    }
}

// Sunken pill for the active page / Píldora hundida para la página activa
const NAV_ITEM_HEIGHT: f32 = 38.0;

fn sunken_pill<'a, Message: 'a>(active: bool, content: Element<'a, Message>) -> Element<'a, Message> {
    const STEPS: usize = 5;
    if !active {
        return container(content)
            .padding(padding(5.0, 12.0, 5.0, 6.0))
            .height(NAV_ITEM_HEIGHT)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into();
    }

    let fill_color = mix(SIDEBAR, TEXT, 0.02);
    let inner = STEPS as f32;
    let mut pill: Element<'a, Message> = container(content)
        .padding(padding(5.0 - inner, 12.0 - inner, 5.0 - inner, 6.0 - inner))
        .height(Length::Fill)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into();
    for step in (0..STEPS).rev() {
        let fade = 1.0 - step as f32 / STEPS as f32;
        let radius = (NAV_ITEM_HEIGHT / 2.0 - step as f32).max(0.0);
        let fill = (step == 0).then_some(iced::Background::Color(fill_color));
        pill = container(pill)
            .padding(1)
            .width(Length::Fill)
            .height(if step == 0 {
                Length::Fixed(NAV_ITEM_HEIGHT)
            } else {
                Length::Fill
            })
            .style(move |_| container::Style {
                background: fill,
                border: iced::Border {
                    radius: radius.into(),
                    width: 1.0,
                    color: mix(fill_color, TEXT, 0.035 * fade * fade),
                },
                ..Default::default()
            })
            .into();
    }
    pill
}

fn mix(base: Color, over: Color, amount: f32) -> Color {
    let blend = |a: f32, b: f32| a + (b - a) * amount;
    Color::from_rgb(blend(base.r, over.r), blend(base.g, over.g), blend(base.b, over.b))
}
