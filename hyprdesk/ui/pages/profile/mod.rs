// Profile page: name, photo and language.
// Página de perfil: nombre, foto e idioma.

mod photo_crop;

use std::path::PathBuf;
use std::time::Duration;

use iced::{
    Alignment, Element, Length, Task,
    widget::{column, container, image, pick_list, row, text, text_input},
};

use crate::backend::features::profile as profile_backend;
use crate::i18n::t;
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;
use photo_crop::PhotoCrop;

const AVATAR_SIZE: u32 = 72;

#[derive(Debug, Clone)]
pub enum Message {
    DisplayNameInputChanged(String),
    ApplyDisplayName,
    ChangePhoto,
    PhotoPicked(Option<PathBuf>),
    CropZoomChanged(f64),
    CropDragStart,
    CropDragMove(f32, f32),
    CropDragEnd,
    CropConfirm,
    CropCancel,
    LanguageChanged(usize),
    LocaleChanged(usize),
    ApplyLocale,
}

pub struct Profile {
    display_name: String,
    display_name_input: String,
    username: String,
    avatar_handle: Option<image::Handle>,
    system_locales: Vec<String>,
    locale_index: usize,
    // 0 English, 1 Spanish / 0 inglés, 1 español
    language_index: usize,
    photo_crop: Option<PhotoCrop>,
}

// Loads an image file as a round avatar / Carga una imagen como avatar redondo
fn make_circular_handle(path: &std::path::Path) -> Option<image::Handle> {
    let data = std::fs::read(path).ok()?;
    let image = ::image::load_from_memory(&data).ok()?;
    let image = image.resize_to_fill(AVATAR_SIZE, AVATAR_SIZE, ::image::imageops::FilterType::Lanczos3);
    let mut rgba = image.to_rgba8();
    let center = AVATAR_SIZE as f32 / 2.0;
    let radius_squared = center * center;
    for y in 0..AVATAR_SIZE {
        for x in 0..AVATAR_SIZE {
            let distance_x = x as f32 + 0.5 - center;
            let distance_y = y as f32 + 0.5 - center;
            if distance_x * distance_x + distance_y * distance_y > radius_squared {
                rgba.get_pixel_mut(x, y)[3] = 0;
            }
        }
    }
    Some(image::Handle::from_rgba(AVATAR_SIZE, AVATAR_SIZE, rgba.into_raw()))
}

// Starts a new HyprDesk and closes this one / Arranca un HyprDesk nuevo y cierra este
fn restart_app() -> Task<Message> {
    Task::perform(async { tokio::time::sleep(Duration::from_millis(200)).await }, |_| {
        let exe = std::env::current_exe().unwrap_or_default();
        let _ = std::process::Command::new(exe).spawn();
        std::process::exit(0);
    })
}

impl Profile {
    pub fn new() -> Self {
        let display_name = profile_backend::current_display_name();
        let avatar_path = profile_backend::current_avatar_path().map(PathBuf::from);
        let system_locales = profile_backend::available_locales();
        let current_locale = profile_backend::current_system_locale();
        Self {
            display_name_input: display_name.clone(),
            display_name,
            username: profile_backend::current_username(),
            avatar_handle: avatar_path.as_deref().and_then(make_circular_handle),
            locale_index: system_locales
                .iter()
                .position(|locale| *locale == current_locale)
                .unwrap_or(0),
            system_locales,
            language_index: if crate::i18n::current_language() == "es" { 1 } else { 0 },
            photo_crop: None,
        }
    }

    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::DisplayNameInputChanged(text) => {
                self.display_name_input = profile_backend::sanitize_display_name(&text);
            }
            Message::ApplyDisplayName => {
                let name = self.display_name_input.trim().to_string();
                if name.is_empty() {
                    shared.toast(t("toast_name_empty"));
                } else if profile_backend::set_display_name(&name) {
                    shared.toast(t("toast_name_updated").replace("{}", &name));
                    self.display_name = name;
                } else {
                    shared.toast(t("toast_name_failed"));
                }
            }
            Message::ChangePhoto => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                            .set_title("Select profile photo")
                            .pick_file()
                            .await
                            .map(|file| file.path().to_path_buf())
                    },
                    Message::PhotoPicked,
                );
            }
            Message::PhotoPicked(path) => {
                if let Some(crop) = path.and_then(PhotoCrop::open) {
                    self.photo_crop = Some(crop);
                }
            }
            Message::CropZoomChanged(zoom) => {
                if let Some(crop) = &mut self.photo_crop {
                    crop.set_zoom(zoom);
                }
            }
            Message::CropDragStart => {
                if let Some(crop) = &mut self.photo_crop {
                    crop.start_drag();
                }
            }
            Message::CropDragMove(x, y) => {
                if let Some(crop) = &mut self.photo_crop {
                    crop.drag_to(x, y);
                }
            }
            Message::CropDragEnd => {
                if let Some(crop) = &mut self.photo_crop {
                    crop.end_drag();
                }
            }
            Message::CropConfirm => {
                if let Some(crop) = self.photo_crop.take() {
                    let (center_x, center_y, radius) = crop.avatar_fractions();
                    match profile_backend::save_cropped_avatar(&crop.path, center_x, center_y, radius) {
                        Some(saved_path) => {
                            self.avatar_handle = make_circular_handle(&PathBuf::from(saved_path));
                            shared.toast(t("toast_photo_updated"));
                        }
                        None => shared.toast(t("toast_photo_failed")),
                    }
                }
            }
            Message::CropCancel => self.photo_crop = None,
            Message::LanguageChanged(index) => {
                self.language_index = index;
                let language = if index == 0 { "en" } else { "es" };
                if language != shared.config.app_lang {
                    shared.config.app_lang = language.to_string();
                    shared.save_config();
                    return restart_app();
                }
            }
            Message::LocaleChanged(index) => self.locale_index = index,
            Message::ApplyLocale => {
                if let Some(locale) = self.system_locales.get(self.locale_index) {
                    if profile_backend::set_system_locale(locale) {
                        shared.toast(t("toast_locale_updated"));
                    } else {
                        shared.toast(t("toast_locale_failed"));
                    }
                }
            }
        }
        Task::none()
    }

    // The crop modal, shown over the whole window / El modal de recorte, sobre toda la ventana
    pub fn crop_view(&self) -> Option<Element<'_, Message>> {
        self.photo_crop.as_ref().map(PhotoCrop::view)
    }

    pub fn avatar(&self) -> Option<&image::Handle> {
        self.avatar_handle.as_ref()
    }

    pub fn name(&self) -> &str {
        &self.display_name
    }

    // ── View / Vista ─────────────────────────────────────────

    pub fn view(&self) -> Element<'_, Message> {
        let avatar: Element<_> = if let Some(handle) = &self.avatar_handle {
            image::Image::new(handle.clone())
                .width(AVATAR_SIZE as f32)
                .height(AVATAR_SIZE as f32)
                .into()
        } else {
            let initials: String = self
                .display_name
                .split_whitespace()
                .filter_map(|word| word.chars().next())
                .take(2)
                .collect::<String>()
                .to_uppercase();
            let initials_text = if initials.is_empty() { "?".to_string() } else { initials };
            container(text(initials_text).size(24).color(iced::Color::WHITE).font(iced::Font {
                weight: iced::font::Weight::ExtraBold,
                ..NUNITO
            }))
            .style(|_| container::Style {
                background: Some(iced::Background::Color(ACCENT)),
                border: iced::Border {
                    radius: 36.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
            .width(AVATAR_SIZE as f32)
            .height(AVATAR_SIZE as f32)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
        };

        let name_column = column![
            text(&self.display_name)
                .size(18)
                .font(iced::Font {
                    weight: iced::font::Weight::Semibold,
                    ..NUNITO
                })
                .color(TEXT),
            text(format!("@{}", self.username)).size(13).color(SUBTEXT),
            secondary_button(t("btn_change_photo"), Message::ChangePhoto),
        ]
        .spacing(6);

        let avatar_row = container(
            row![avatar, name_column]
                .spacing(20)
                .align_y(Alignment::Center)
                .padding(padding(20.0, 20.0, 20.0, 20.0)),
        )
        .width(Length::Fill);

        let photo_card = card(Some(t("section_photo")), vec![avatar_row.into()]);

        let name_input = row![
            text_input(&self.display_name, &self.display_name_input)
                .on_input(Message::DisplayNameInputChanged)
                .on_submit(Message::ApplyDisplayName)
                .style(input_style)
                .padding(padding(7.0, 10.0, 7.0, 10.0))
                .width(if narrow() { Length::Fill } else { Length::Fixed(220.0) }),
            primary_button(t("btn_apply"), Message::ApplyDisplayName),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let name_card = card(
            Some(t("section_user_info")),
            vec![info_row(
                Icon::Person,
                t("row_display_name"),
                Some(t("row_display_name_sub")),
                ACCENT,
                Some(name_input.into()),
            )],
        );

        let language_options = vec!["English".to_string(), "Español".to_string()];
        let selected_language = language_options.get(self.language_index).cloned();
        let language_dropdown = pick_list(language_options, selected_language, |chosen: String| {
            let index = if chosen == "Español" { 1 } else { 0 };
            Message::LanguageChanged(index)
        })
        .width(160)
        .style(pick_list_style)
        .menu_style(menu_style);

        let mut language_rows = vec![info_row(
            Icon::Globe,
            t("row_app_language"),
            Some(t("row_app_language_sub")),
            ACCENT,
            Some(language_dropdown.into()),
        )];

        if self.system_locales.is_empty() {
            language_rows.push(card_separator());
            language_rows.push(info_row(
                Icon::Warning,
                t("row_system_language"),
                Some(t("localectl_unavailable")),
                AMBER,
                None,
            ));
        } else {
            let locale_selected = self.system_locales.get(self.locale_index).cloned();
            let locales = self.system_locales.clone();
            let locale_dropdown = pick_list(self.system_locales.clone(), locale_selected, move |chosen: String| {
                let index = locales.iter().position(|locale| *locale == chosen).unwrap_or(0);
                Message::LocaleChanged(index)
            })
            .width(if narrow() { Length::Fill } else { Length::Fixed(220.0) })
            .style(pick_list_style)
            .menu_style(menu_style);

            let locale_row = row![locale_dropdown, primary_button(t("btn_apply"), Message::ApplyLocale)]
                .spacing(8)
                .align_y(Alignment::Center);

            language_rows.push(card_separator());
            language_rows.push(info_row(
                Icon::Globe,
                t("row_system_language"),
                Some(t("row_system_language_sub")),
                ACCENT,
                Some(locale_row.into()),
            ));
        }

        let language_card = card(Some(t("section_language")), language_rows);

        page_content(vec![
            page_title(t("title_profile")),
            photo_card,
            name_card,
            language_card,
        ])
    }
}
