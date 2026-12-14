// Opacity page: global window opacity and per-app rules.
// Página de opacidad: opacidad global de ventanas y reglas por app.

use std::collections::HashMap;
use std::time::Duration;

use iced::{
    Alignment, Element, Length, Task,
    widget::{button, column, container, row, slider, text, text_input},
};

use crate::backend::common::WindowState;
use crate::backend::features::opacity::{self as opacity_backend, AppOpacity};
use crate::config::Config;
use crate::i18n::t;
use crate::ui::debounced::{Debounced, after};
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;

const DELAY: Duration = Duration::from_millis(120);

#[derive(Debug, Clone)]
pub enum Message {
    // Opacity in percent / Opacidad en porcentaje
    GlobalChanged(WindowState, f64),
    ApplyGlobal(WindowState, u64),
    AppChanged(String, f64),
    ApplyApp(String, u64, f64),
    AddApp,
    RemoveApp(String),
    CustomClassChanged(String),
    WindowClassSelected(String),
    RefreshOpenWindows,
}

// A per-app opacity waiting for keep/revert / Una opacidad por app esperando mantener/revertir
struct AppOpacityConfirm {
    app: String,
    old_value: f64,
}

pub struct Opacity {
    available: bool,
    // Global opacity in percent / Opacidad global en porcentaje
    global_active: Debounced,
    global_inactive: Debounced,
    app_opacities: Vec<AppOpacity>,
    app_opacity_applied: HashMap<String, f64>,
    app_opacity_debounce: u64,
    app_opacity_confirm: Option<AppOpacityConfirm>,
    open_window_classes: Vec<String>,
    open_window_count: usize,
    custom_class_input: String,
    selected_window_class: Option<String>,
}

fn percent_to_fraction(percent: u32) -> f64 {
    percent as f64 / 100.0
}

impl Opacity {
    pub fn new() -> Self {
        let opacities = opacity_backend::current_opacities();
        let app_opacities = opacity_backend::saved_app_opacities();
        let mut page = Self {
            available: opacity_backend::hyprctl_available(),
            global_active: Debounced::new((opacities.active * 100.0).round() as u32),
            global_inactive: Debounced::new((opacities.inactive * 100.0).round() as u32),
            app_opacity_applied: app_opacities
                .iter()
                .map(|entry| (entry.app.clone(), entry.active))
                .collect(),
            app_opacities,
            app_opacity_debounce: 0,
            app_opacity_confirm: None,
            open_window_classes: Vec::new(),
            open_window_count: 0,
            custom_class_input: String::new(),
            selected_window_class: None,
        };
        page.refresh_open_windows();
        page
    }

    // Open window classes that have no rule yet / Clases de ventanas abiertas que aún no tienen regla
    fn refresh_open_windows(&mut self) {
        self.open_window_classes = opacity_backend::open_window_classes();
        self.open_window_count = self.open_window_classes.len();
        let with_rule: Vec<_> = self.app_opacities.iter().map(|entry| entry.app.clone()).collect();
        self.open_window_classes.retain(|class| !with_rule.contains(class));
    }

    fn apply_global(window: WindowState, percent: u32, config: &mut Config) -> Result<(), String> {
        opacity_backend::set_opacity(window, percent_to_fraction(percent))?;
        match window {
            WindowState::Active => config.opacity_active = percent_to_fraction(percent),
            WindowState::Inactive => config.opacity_inactive = percent_to_fraction(percent),
        }
        Ok(())
    }

    fn global(&self, window: WindowState) -> &Debounced {
        match window {
            WindowState::Active => &self.global_active,
            WindowState::Inactive => &self.global_inactive,
        }
    }

    fn global_mut(&mut self, window: WindowState) -> &mut Debounced {
        match window {
            WindowState::Active => &mut self.global_active,
            WindowState::Inactive => &mut self.global_inactive,
        }
    }

    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::GlobalChanged(window, value) => {
                let stamp = self.global_mut(window).change(value as u32);
                after(DELAY, Message::ApplyGlobal(window, stamp))
            }
            Message::ApplyGlobal(window, stamp) => {
                let setting = self.global(window);
                if setting.is_latest(stamp) {
                    let value = setting.value;
                    match Self::apply_global(window, value, &mut shared.config) {
                        Ok(()) => {
                            shared.save_config();
                            self.global_mut(window).mark_applied(value);
                            shared.start_countdown();
                        }
                        Err(error) => shared.toast_error("toast_opacity_failed", &error),
                    }
                    shared.refresh_conflicts();
                }
                Task::none()
            }
            Message::AppChanged(app, value) => {
                if let Some(entry) = self.app_opacities.iter_mut().find(|entry| entry.app == app) {
                    entry.active = value / 100.0;
                }
                self.app_opacity_debounce = self.app_opacity_debounce.wrapping_add(1);
                let stamp = self.app_opacity_debounce;
                after(DELAY, Message::ApplyApp(app, stamp, value / 100.0))
            }
            Message::ApplyApp(app, stamp, value) => {
                if stamp == self.app_opacity_debounce {
                    if let Err(error) = opacity_backend::set_app_opacity(&app, value) {
                        shared.toast_error("toast_override_failed", &error);
                        return Task::none();
                    }
                    let previous = *self.app_opacity_applied.get(&app).unwrap_or(&value);
                    self.app_opacity_applied.insert(app.clone(), value);
                    let already_pending = self
                        .app_opacity_confirm
                        .as_ref()
                        .is_some_and(|pending| pending.app == app);
                    if !already_pending {
                        self.app_opacity_confirm = Some(AppOpacityConfirm {
                            app,
                            old_value: previous,
                        });
                    }
                    shared.start_countdown();
                }
                Task::none()
            }
            Message::AddApp => {
                let class = self
                    .selected_window_class
                    .clone()
                    .unwrap_or_else(|| self.custom_class_input.trim().to_string());
                if class.is_empty() || self.app_opacities.iter().any(|entry| entry.app == class) {
                    return Task::none();
                }
                if opacity_backend::set_app_opacity(&class, 0.9).is_ok() {
                    self.app_opacities.push(AppOpacity {
                        app: class.clone(),
                        active: 0.9,
                    });
                    self.custom_class_input.clear();
                    self.selected_window_class = None;
                    self.open_window_classes.retain(|open| *open != class);
                    shared.toast(t("toast_override_added").replace("{}", &class));
                } else {
                    shared.toast(t("toast_override_failed"));
                }
                Task::none()
            }
            Message::RemoveApp(app) => {
                if opacity_backend::remove_app_opacity(&app).is_ok() {
                    self.app_opacities.retain(|entry| entry.app != app);
                    shared.toast(t("toast_override_removed").replace("{}", &app));
                    self.open_window_classes = opacity_backend::open_window_classes();
                }
                Task::none()
            }
            Message::CustomClassChanged(text) => {
                self.custom_class_input = text;
                self.selected_window_class = None;
                Task::none()
            }
            Message::WindowClassSelected(class) => {
                self.selected_window_class = Some(class.clone());
                self.custom_class_input = class;
                Task::none()
            }
            Message::RefreshOpenWindows => {
                self.refresh_open_windows();
                Task::none()
            }
        }
    }

    // ── Keep / revert / Mantener / revertir ──────────────────

    pub fn pending_labels(&self) -> Vec<String> {
        let mut labels = Vec::new();
        if self.global_active.is_pending() {
            labels.push(t("confirm_opacity_active"));
        }
        if self.global_inactive.is_pending() {
            labels.push(t("confirm_opacity_inactive"));
        }
        if let Some(pending) = &self.app_opacity_confirm {
            labels.push(t("confirm_app_opacity").replace("{}", &pending.app));
        }
        labels
    }

    pub fn keep(&mut self) {
        self.global_active.keep();
        self.global_inactive.keep();
        self.app_opacity_confirm = None;
    }

    pub fn revert(&mut self, shared: &mut Shared) {
        for window in [WindowState::Active, WindowState::Inactive] {
            if let Some(previous) = self.global_mut(window).take_revert() {
                let _ = Self::apply_global(window, previous, &mut shared.config);
                shared.save_config();
            }
        }
        if let Some(pending) = self.app_opacity_confirm.take() {
            let _ = opacity_backend::set_app_opacity(&pending.app, pending.old_value);
            self.app_opacity_applied.insert(pending.app.clone(), pending.old_value);
            if let Some(entry) = self.app_opacities.iter_mut().find(|entry| entry.app == pending.app) {
                entry.active = pending.old_value;
            }
        }
    }

    // ── View / Vista ─────────────────────────────────────────

    pub fn view<'a>(&'a self, shared: &'a Shared) -> Element<'a, Message> {
        if !self.available {
            return page_content(vec![
                page_title(t("title_opacity")),
                card(
                    Some(t("section_global_opacity")),
                    vec![info_row(
                        Icon::Warning,
                        t("row_tool_missing"),
                        Some(t("row_hyprctl_missing_sub")),
                        AMBER,
                        None,
                    )],
                ),
            ]);
        }

        let active_percent = self.global_active.value;
        let inactive_percent = self.global_inactive.value;

        let active_badge = value_badge(format!("{active_percent}%"), ACCENT);
        let inactive_badge = value_badge(format!("{inactive_percent}%"), ACCENT);

        let active_slider = slider(10.0..=100.0f64, active_percent as f64, |value| {
            Message::GlobalChanged(WindowState::Active, value)
        })
        .step(1.0)
        .width(Length::Fill)
        .style(slider_style(ACCENT));

        let inactive_slider = slider(10.0..=100.0f64, inactive_percent as f64, |value| {
            Message::GlobalChanged(WindowState::Inactive, value)
        })
        .step(1.0)
        .width(Length::Fill)
        .style(slider_style(ACCENT));

        let mut global_rows: Vec<Element<'_, Message>> = vec![
            info_row_compact(
                Icon::Eye,
                t("row_active_opacity"),
                Some(t("row_active_opacity_sub")),
                ACCENT,
                Some(active_badge),
            ),
            slider_row(active_slider),
            card_separator(),
            info_row_compact(
                Icon::EyeOff,
                t("row_inactive_opacity"),
                Some(t("row_inactive_opacity_sub")),
                ACCENT,
                Some(inactive_badge),
            ),
            slider_row(inactive_slider),
        ];
        // The user's config overrides the opacity / La config del usuario pisa la opacidad
        if shared.conflicts.opacity_active || shared.conflicts.opacity_inactive {
            global_rows.push(card_separator());
            global_rows.push(info_row(
                Icon::Warning,
                t("row_overridden"),
                Some(t("row_overridden_sub")),
                AMBER,
                None,
            ));
        }
        let global_card = card(Some(t("section_global_opacity")), global_rows);

        let overrides_card = self.app_overrides_card();

        page_content(vec![page_title(t("title_opacity")), global_card, overrides_card])
    }

    fn app_overrides_card(&self) -> Element<'_, Message> {
        let mut rows: Vec<Element<_>> = Vec::new();

        for (index, entry) in self.app_opacities.iter().enumerate() {
            let percent = (entry.active * 100.0) as u32;
            let app_name = entry.app.clone();
            let slider_app = entry.app.clone();
            let remove_label = t("btn_remove");

            let opacity_slider = slider(10.0..=100.0f64, entry.active * 100.0, move |value| {
                Message::AppChanged(slider_app.clone(), value)
            })
            .step(1.0)
            .width(Length::Fill)
            .style(slider_style(ACCENT));

            let entry_row = container(
                row![
                    text(&entry.app)
                        .size(13)
                        .color(TEXT)
                        .font(iced::Font {
                            weight: iced::font::Weight::Semibold,
                            ..NUNITO
                        })
                        .width(120),
                    opacity_slider,
                    text(format!("{percent}%"))
                        .size(12)
                        .color(SUBTEXT)
                        .font(iced::Font {
                            weight: iced::font::Weight::ExtraBold,
                            ..NUNITO
                        })
                        .width(35),
                    button(text(remove_label).size(12).font(iced::Font {
                        weight: iced::font::Weight::Semibold,
                        ..NUNITO
                    }))
                    .style(secondary_button_style)
                    .padding(padding(5.0, 10.0, 5.0, 10.0))
                    .on_press(Message::RemoveApp(app_name)),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .padding(padding(10.0, 16.0, 10.0, 16.0)),
            )
            .width(Length::Fill);

            rows.push(entry_row.into());
            if index < self.app_opacities.len() - 1 {
                rows.push(card_separator());
            }
        }

        if self.app_opacities.is_empty() {
            rows.push(
                container(text(t("add_override_open_apps")).size(13).color(SUBTEXT))
                    .padding(padding(12.0, 16.0, 12.0, 16.0))
                    .into(),
            );
        } else {
            rows.push(card_separator());
        }

        let mut add_rows: Vec<Element<_>> = Vec::new();

        let header = row![
            text(t("add_override_open_apps"))
                .size(13)
                .color(TEXT)
                .font(iced::Font {
                    weight: iced::font::Weight::Semibold,
                    ..NUNITO
                })
                .width(Length::Fill),
            button(text(t("btn_refresh")).size(12).font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..NUNITO
            }))
            .style(secondary_button_style)
            .padding(padding(5.0, 10.0, 5.0, 10.0))
            .on_press(Message::RefreshOpenWindows),
        ]
        .align_y(Alignment::Center);

        add_rows.push(header.into());

        if self.open_window_classes.is_empty() {
            let hint = if self.open_window_count > 0 {
                t("add_override_all_added")
            } else {
                t("add_override_no_open")
            };
            add_rows.push(text(hint).size(12).color(SUBTEXT).into());
        } else {
            let chips: Vec<Element<_>> = self
                .open_window_classes
                .iter()
                .map(|class| {
                    let is_selected = self.selected_window_class.as_deref() == Some(class.as_str());
                    let selected_class = class.clone();
                    button(text(class).size(12).color(if is_selected { ACCENT } else { TEXT }))
                        .style(move |_, status| iced::widget::button::Style {
                            background: Some(iced::Background::Color(if is_selected {
                                color_with_alpha(ACCENT, 0.12)
                            } else if matches!(status, iced::widget::button::Status::Hovered) {
                                color_with_alpha(TEXT, 0.06)
                            } else {
                                color_with_alpha(TEXT, 0.04)
                            })),
                            border: iced::Border {
                                color: if is_selected {
                                    color_with_alpha(ACCENT, 0.3)
                                } else {
                                    color_with_alpha(TEXT, 0.1)
                                },
                                width: 1.0,
                                radius: 14.0.into(),
                            },
                            text_color: if is_selected { ACCENT } else { TEXT },
                            ..Default::default()
                        })
                        .padding(padding(4.0, 10.0, 4.0, 10.0))
                        .on_press(Message::WindowClassSelected(selected_class))
                        .into()
                })
                .collect();

            add_rows.push(
                iced::widget::scrollable(iced::widget::row(chips).spacing(6))
                    .direction(iced::widget::scrollable::Direction::Horizontal(
                        iced::widget::scrollable::Scrollbar::default(),
                    ))
                    .into(),
            );
        }

        let placeholder = t("add_override_custom_placeholder");
        let add_row = row![
            text_input(&placeholder, &self.custom_class_input)
                .on_input(Message::CustomClassChanged)
                .on_submit(Message::AddApp)
                .style(input_style)
                .padding(padding(7.0, 10.0, 7.0, 10.0))
                .width(Length::Fill),
            primary_button(t("btn_add"), Message::AddApp),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        add_rows.push(add_row.into());

        rows.push(
            container(column(add_rows).spacing(8).padding(padding(12.0, 16.0, 12.0, 16.0)))
                .width(Length::Fill)
                .into(),
        );

        card(Some(t("section_app_overrides")), rows)
    }
}
