// App shell: navigation, sidebar, toast and the shared keep/revert bar.
// Each page owns its state and messages; this file only routes between them.
// Estructura de la app: navegación, barra lateral, aviso y la barra común de mantener/revertir.
// Cada página tiene su propio estado y mensajes; este fichero solo los reparte.

use std::time::Duration;

use iced::widget::{button, column, container, image, row, rule, scrollable, space, text, text_input};
use iced::{self, Alignment, Color, Element, Length, Subscription, Task, Theme};

use crate::backend::common::{autostart, hyprland};
use crate::config;
use crate::i18n::t;
use crate::ui::pages::{appearance, brightness, monitors, opacity, profile, sound, system};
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
    Sound,
    System,
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    WindowResized(f32),
    ClearToast,
    SidebarSearch(String),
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
    Sound(sound::Message),
    System(system::Message),
}

pub struct App {
    page: Page,
    shared: Shared,
    logo: image::Handle,
    update_available: Option<String>,
    sidebar_search: String,

    brightness: brightness::Brightness,
    monitors: monitors::Monitors,
    opacity: opacity::Opacity,
    appearance: appearance::Appearance,
    profile: profile::Profile,
    sound: sound::Sound,
    system: system::System,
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
            sidebar_search: String::new(),
            brightness: brightness::Brightness::new(&shared.config),
            monitors: monitors::Monitors::new(),
            opacity: opacity::Opacity::new(),
            appearance: appearance::Appearance::new(&mut shared),
            profile: profile::Profile::new(),
            sound: sound::Sound::default(),
            system: system::System::default(),
            shared,
        };

        let update_check = Task::perform(
            crate::backend::common::update::check_latest_version(),
            Message::UpdateChecked,
        );
        let window_width = iced::window::latest()
            .and_then(iced::window::size)
            .map(|size| Message::WindowResized(size.width));
        (app, Task::batch([update_check, window_width]))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let shared = &mut self.shared;
        match message {
            Message::Navigate(page) => {
                self.page = page;
                match page {
                    Page::Sound => return self.sound.open().map(Message::Sound),
                    Page::System => return self.system.open().map(Message::System),
                    _ => {}
                }
            }
            Message::WindowResized(width) => widgets::set_window_width(width),
            Message::ClearToast => shared.toast = None,
            Message::SidebarSearch(query) => self.sidebar_search = query,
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
                let task = self.brightness.update(message, shared).map(Message::Brightness);
                if self.pending_labels().is_empty() {
                    self.shared.confirm_seconds_left = None;
                }
                return task;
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
            Message::Sound(message) => {
                return self.sound.update(message, shared).map(Message::Sound);
            }
            Message::System(message) => {
                return self.system.update(message, shared).map(Message::System);
            }
        }
        Task::none()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![iced::window::resize_events().map(|(_, size)| Message::WindowResized(size.width))];
        if self.shared.toast.is_some() {
            subscriptions.push(iced::time::every(Duration::from_secs(3)).map(|_| Message::ClearToast));
        }
        // Also follows the wallpaper colors / También sigue los colores del fondo
        let counting_down = self.shared.confirm_seconds_left.is_some_and(|seconds| seconds > 0);
        if counting_down || self.shared.config.dynamic_border_color {
            subscriptions.push(iced::time::every(Duration::from_secs(1)).map(|_| Message::ConfirmTick));
        }
        if self.page == Page::Brightness {
            subscriptions.push(
                iced::time::every(brightness::REFRESH).map(|_| Message::Brightness(brightness::Message::Refresh)),
            );
        }
        if self.page == Page::Sound {
            subscriptions.push(iced::time::every(sound::REFRESH).map(|_| Message::Sound(sound::Message::Refresh)));
        }
        Subscription::batch(subscriptions)
    }

    fn pending_labels(&self) -> Vec<String> {
        let mut pending = self.monitors.pending_labels();
        pending.extend(self.brightness.pending_labels());
        pending.extend(self.opacity.pending_labels());
        pending.extend(self.appearance.pending_labels());
        pending
    }

    fn confirm_label(&self) -> String {
        let mut pending = self.pending_labels();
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
            Page::Sound => self.sound.view().map(Message::Sound),
            Page::System => self.system.view().map(Message::System),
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
        let query = self.sidebar_search.trim().to_lowercase();
        let searching = !query.is_empty();
        let matches = |label: &str, keywords: &str| {
            !searching || label.to_lowercase().contains(&query) || keywords.contains(&query)
        };

        // The input is transparent so the magnifier shows / El campo es transparente para que se vea la lupa
        let search_field = iced::widget::stack![
            container(space::horizontal())
                .width(Length::Fill)
                .height(SEARCH_HEIGHT)
                .style(|_| container::Style {
                    background: Some(iced::Background::Color(color_with_alpha(TEXT, 0.06))),
                    border: iced::Border {
                        radius: (SEARCH_HEIGHT / 2.0).into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
            container(widgets::icon_svg(widgets::Icon::Search, 13.0, SUBTEXT))
                .height(SEARCH_HEIGHT)
                .align_y(Alignment::Center)
                .padding(padding(0.0, 0.0, 0.0, 12.0)),
            text_input(&t("sidebar_search"), &self.sidebar_search)
                .on_input(Message::SidebarSearch)
                .size(13)
                .padding(padding(7.0, 14.0, 7.0, 32.0))
                .style(sidebar_search_style),
        ];
        let search = container(search_field).padding(padding(10.0, 12.0, 16.0, 12.0));

        let mut list: Vec<Element<_>> = Vec::new();
        if matches(
            self.profile.name(),
            "perfil profile cuenta account avatar foto photo idioma language",
        ) {
            list.push(self.profile_entry());
        }
        for group in NAV_GROUPS {
            let entries: Vec<Element<_>> = group
                .iter()
                .filter(|item| matches(&t(item.label), item.keywords))
                .map(|item| self.nav_entry(item))
                .collect();
            if entries.is_empty() {
                continue;
            }
            if !list.is_empty() && !searching {
                list.push(space::vertical().height(12).into());
            }
            list.push(column(entries).spacing(2).into());
        }
        if list.is_empty() {
            list.push(
                container(text(t("sidebar_no_results")).size(12).color(SUBTEXT))
                    .padding(padding(8.0, 12.0, 0.0, 12.0))
                    .into(),
            );
        }

        // The list scrolls when the window is short / La lista se desplaza si la ventana es baja
        let nav = scrollable(column(list).spacing(2).padding(padding(0.0, 10.0, 10.0, 10.0)))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4).margin(2),
            ))
            .height(Length::Fill);

        let mut bottom: Vec<Element<_>> = Vec::new();
        if let Some(ref version) = self.update_available {
            bottom.push(self.update_notice(version));
        }
        bottom.push(
            container(
                column![
                    text(concat!("v", env!("CARGO_PKG_VERSION")))
                        .size(10)
                        .color(SUBTEXT)
                        .font(NUNITO),
                    text("by Besori").size(11).color(SUBTEXT).font(NUNITO),
                ]
                .spacing(4),
            )
            .padding(padding(8.0, 0.0, 16.0, 20.0))
            .width(Length::Fill)
            .into(),
        );

        let brand = container(
            row![
                image(self.logo.clone()).width(35).height(35),
                text("HyprDesk").size(17).color(TEXT).font(iced::Font {
                    weight: iced::font::Weight::ExtraBold,
                    ..NUNITO
                }),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding(padding(20.0, 16.0, 6.0, 16.0))
        .width(Length::Fill);

        container(column![brand, search, nav, column(bottom)])
            .width(widgets::SIDEBAR_WIDTH)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(iced::Background::Color(SIDEBAR)),
                ..Default::default()
            })
            .into()
    }

    fn profile_entry(&self) -> Element<'_, Message> {
        let active = self.page == Page::Profile;
        let avatar: Element<_> = match self.profile.avatar() {
            Some(handle) => image(handle.clone()).width(34).height(34).into(),
            None => container(widgets::icon_svg(widgets::Icon::Person, 18.0, Color::WHITE))
                .width(34)
                .height(34)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|_| container::Style {
                    background: Some(iced::Background::Color(Color::from_rgb8(0x8E, 0x8E, 0x93))),
                    border: iced::Border {
                        radius: 17.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .into(),
        };
        let content = row![
            avatar,
            column![
                text(self.profile.name()).size(14).color(TEXT).font(nav_font(active)),
                text(t("nav_profile")).size(11).color(SUBTEXT).font(NUNITO),
            ]
            .spacing(0),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        button(sunken_pill(active, PROFILE_HEIGHT, content.into()))
            .width(Length::Fill)
            .padding(0)
            .style(move |_, status| nav_style(active, status))
            .on_press(Message::Navigate(Page::Profile))
            .into()
    }

    fn nav_entry(&self, item: &NavItem) -> Element<'_, Message> {
        let active = self.page == item.page;
        let fill = item.color;
        let tile = container(widgets::icon_svg(item.icon, 14.0, Color::WHITE))
            .width(28)
            .height(28)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style({
                move |_| container::Style {
                    background: Some(iced::Background::Color(fill)),
                    border: iced::Border {
                        radius: 14.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            });
        let content = row![tile, text(t(item.label)).size(14).color(TEXT).font(nav_font(active)),]
            .spacing(10)
            .align_y(Alignment::Center);
        nav_button(content.into(), active, Message::Navigate(item.page))
    }

    fn update_notice(&self, version: &str) -> Element<'_, Message> {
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

        container(row![open_btn, dismiss_btn].spacing(2).align_y(Alignment::Center))
            .padding(padding(10.0, 6.0, 4.0, 10.0))
            .width(Length::Fill)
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

// ── Sidebar items / Elementos de la barra lateral ────────────

struct NavItem {
    page: Page,
    icon: widgets::Icon,
    label: &'static str,
    color: Color,
    // Extra search words in both languages / Palabras de búsqueda extra en los dos idiomas
    keywords: &'static str,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

const NAV_GROUPS: [&[NavItem]; 3] = [
    &[
        NavItem {
            page: Page::Brightness,
            icon: widgets::Icon::Sun,
            label: "nav_brightness",
            color: rgb(0xFF, 0x9F, 0x0A),
            keywords: "brillo brightness noche night temperatura temperature luz light",
        },
        NavItem {
            page: Page::Monitors,
            icon: widgets::Icon::Monitor,
            label: "nav_monitors",
            color: rgb(0x0A, 0x84, 0xFF),
            keywords: "pantalla display resolución resolution escala scale hz",
        },
    ],
    &[
        NavItem {
            page: Page::Appearance,
            icon: widgets::Icon::Palette,
            label: "nav_appearance",
            color: rgb(0x1C, 0x1C, 0x1E),
            keywords: "tema theme oscuro dark claro light borde border color desenfoque blur sombra shadow",
        },
        NavItem {
            page: Page::Opacity,
            icon: widgets::Icon::Eye,
            label: "nav_opacity",
            color: rgb(0x5E, 0x5C, 0xE6),
            keywords: "transparencia transparency opacidad opacity",
        },
    ],
    &[
        NavItem {
            page: Page::Sound,
            icon: widgets::Icon::Volume,
            label: "nav_sound",
            color: rgb(0xFF, 0x37, 0x5F),
            keywords: "sonido sound volumen volume altavoces speakers cascos headphones micrófono microphone audio",
        },
        NavItem {
            page: Page::System,
            icon: widgets::Icon::Info,
            label: "nav_system",
            color: rgb(0x63, 0x63, 0x66),
            keywords: "equipo computer sistema system acerca about cpu gpu memoria memory disco disk",
        },
    ],
];

const NAV_ITEM_HEIGHT: f32 = 38.0;
const SEARCH_HEIGHT: f32 = 32.0;
const PROFILE_HEIGHT: f32 = 50.0;

fn nav_font(active: bool) -> iced::Font {
    iced::Font {
        weight: if active {
            iced::font::Weight::ExtraBold
        } else {
            iced::font::Weight::Semibold
        },
        ..NUNITO
    }
}

fn nav_style(active: bool, status: button::Status) -> button::Style {
    button::Style {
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
        text_color: TEXT,
        ..Default::default()
    }
}

fn nav_button<'a>(content: Element<'a, Message>, active: bool, on_press: Message) -> Element<'a, Message> {
    button(sunken_pill(active, NAV_ITEM_HEIGHT, content))
        .width(Length::Fill)
        .padding(0)
        .style(move |_, status| nav_style(active, status))
        .on_press(on_press)
        .into()
}

fn sidebar_search_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: iced::Background::Color(Color::TRANSPARENT),
        border: iced::Border {
            radius: (SEARCH_HEIGHT / 2.0).into(),
            width: 1.0,
            color: if matches!(status, text_input::Status::Focused { .. }) {
                color_with_alpha(ACCENT, 0.5)
            } else {
                Color::TRANSPARENT
            },
        },
        icon: SUBTEXT,
        placeholder: SUBTEXT,
        value: TEXT,
        selection: color_with_alpha(ACCENT, 0.3),
    }
}

// Sunken pill for the active page / Píldora hundida para la página activa
fn sunken_pill<'a, Message: 'a>(active: bool, height: f32, content: Element<'a, Message>) -> Element<'a, Message> {
    const STEPS: usize = 5;
    if !active {
        return container(content)
            .padding(padding(5.0, 12.0, 5.0, 6.0))
            .height(height)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into();
    }
    // Opaque colors look the same on any GPU / Los colores opacos se ven igual en cualquier GPU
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
        let radius = (height / 2.0 - step as f32).max(0.0);
        let fill = (step == 0).then_some(iced::Background::Color(fill_color));
        pill = container(pill)
            .padding(1)
            .width(Length::Fill)
            .height(if step == 0 { Length::Fixed(height) } else { Length::Fill })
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
