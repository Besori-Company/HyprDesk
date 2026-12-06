// Photo crop: pick a round area of an image for the avatar.
// Recorte de foto: elegir una zona redonda de una imagen para el avatar.

use std::path::PathBuf;

use iced::{
    Alignment, Element, Length,
    widget::{column, container, image, row, slider, text},
};

use super::Message;
use crate::i18n::t;
use crate::ui::theme::*;
use crate::ui::widgets::*;

const PREVIEW_SIZE: u32 = 340;

// Big photos are scaled down first / Las fotos grandes se reducen primero
const MAX_SIDE: u32 = 1024;
const MAX_ZOOM: f32 = 5.0;

pub struct PhotoCrop {
    pub path: PathBuf,
    source_rgba: ::image::RgbaImage,
    image_width: u32,
    image_height: u32,
    pub zoom: f32,
    // -1..1, from the image center / -1..1, desde el centro de la imagen
    offset_x: f32,
    offset_y: f32,
    dragging: bool,
    last_drag_position: Option<(f32, f32)>,
    preview: Option<image::Handle>,
}

impl PhotoCrop {
    pub fn open(path: PathBuf) -> Option<Self> {
        let data = std::fs::read(&path).ok()?;
        let image = ::image::load_from_memory(&data).ok()?;
        let (original_width, original_height) = (image.width(), image.height());
        let (width, height) = if original_width > MAX_SIDE || original_height > MAX_SIDE {
            if original_width >= original_height {
                (MAX_SIDE, original_height * MAX_SIDE / original_width)
            } else {
                (original_width * MAX_SIDE / original_height, MAX_SIDE)
            }
        } else {
            (original_width, original_height)
        };
        let scaled = if (width, height) != (original_width, original_height) {
            image.resize(width, height, ::image::imageops::FilterType::Lanczos3)
        } else {
            image
        };
        let mut crop = Self {
            path,
            source_rgba: scaled.to_rgba8(),
            image_width: width,
            image_height: height,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            dragging: false,
            last_drag_position: None,
            preview: None,
        };
        crop.refresh_preview();
        Some(crop)
    }

    fn refresh_preview(&mut self) {
        self.preview = make_preview_handle(
            &self.source_rgba,
            self.image_width,
            self.image_height,
            self.zoom,
            self.offset_x,
            self.offset_y,
        );
    }

    pub fn set_zoom(&mut self, zoom: f64) {
        self.zoom = (zoom as f32).clamp(1.0, MAX_ZOOM);
        self.offset_x = self.offset_x.clamp(-1.0, 1.0);
        self.offset_y = self.offset_y.clamp(-1.0, 1.0);
        self.refresh_preview();
    }

    pub fn start_drag(&mut self) {
        self.dragging = true;
        self.last_drag_position = None;
    }

    pub fn drag_to(&mut self, x: f32, y: f32) {
        if !self.dragging {
            return;
        }
        if let Some((last_x, last_y)) = self.last_drag_position {
            let half = PREVIEW_SIZE as f32 / 2.0;
            self.offset_x = (self.offset_x - (x - last_x) / half).clamp(-1.0, 1.0);
            self.offset_y = (self.offset_y - (y - last_y) / half).clamp(-1.0, 1.0);
            self.refresh_preview();
        }
        self.last_drag_position = Some((x, y));
    }

    pub fn end_drag(&mut self) {
        self.dragging = false;
        self.last_drag_position = None;
    }

    // Center and radius as fractions of the image / Centro y radio como fracciones de la imagen
    pub fn avatar_fractions(&self) -> (f32, f32, f32) {
        let short_side = self.image_width.min(self.image_height) as f32;
        let crop_size = (short_side / self.zoom.max(0.1)).max(1.0).min(short_side);
        let max_shift_x = ((self.image_width as f32 - crop_size) / 2.0).max(0.0);
        let max_shift_y = ((self.image_height as f32 - crop_size) / 2.0).max(0.0);
        let center_x = (self.image_width as f32 / 2.0 + self.offset_x * max_shift_x) / self.image_width as f32;
        let center_y = (self.image_height as f32 / 2.0 + self.offset_y * max_shift_y) / self.image_height as f32;
        let radius = (crop_size / 2.0) / short_side;
        (center_x, center_y, radius)
    }

    // Modal with the round preview, zoom and buttons / Modal con la vista previa redonda, el zoom y los botones
    pub fn view(&self) -> Element<'_, Message> {
        let preview_size = PREVIEW_SIZE as f32;

        // Drag to move, scroll to zoom / Arrastrar para mover, rueda para zoom
        let preview_image: Element<_> = if let Some(ref handle) = self.preview {
            image::Image::new(handle.clone())
                .width(preview_size)
                .height(preview_size)
                .into()
        } else {
            container(iced::widget::Space::new().width(preview_size).height(preview_size))
                .width(preview_size)
                .height(preview_size)
                .style(|_| container::Style {
                    background: Some(iced::Background::Color(ACCENT)),
                    border: iced::Border {
                        radius: (PREVIEW_SIZE as f32 / 2.0).into(),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .into()
        };

        let preview_interactive = iced::widget::mouse_area(
            // Background behind the circle mask / Fondo detrás de la máscara circular
            container(preview_image)
                .width(preview_size)
                .height(preview_size)
                .style(|_| container::Style {
                    background: Some(iced::Background::Color(BACKGROUND)),
                    ..Default::default()
                }),
        )
        .on_press(Message::CropDragStart)
        .on_release(Message::CropDragEnd)
        .on_move(|position| Message::CropDragMove(position.x, position.y))
        .on_scroll(|delta| {
            let scroll = match delta {
                iced::mouse::ScrollDelta::Lines { y, .. } => y,
                iced::mouse::ScrollDelta::Pixels { y, .. } => y / 30.0,
            };
            Message::CropZoomChanged((self.zoom + scroll * 0.15).clamp(1.0, 5.0) as f64)
        });

        // Zoom slider with − and + / Deslizador de zoom con − y +
        let zoom_minus = iced::widget::button(text("−").size(16).color(SUBTEXT))
            .style(secondary_button_style)
            .padding(padding(4.0, 11.0, 4.0, 11.0))
            .on_press(Message::CropZoomChanged((self.zoom - 0.25).max(1.0) as f64));

        let zoom_plus = iced::widget::button(text("+").size(16).color(SUBTEXT))
            .style(secondary_button_style)
            .padding(padding(4.0, 11.0, 4.0, 11.0))
            .on_press(Message::CropZoomChanged((self.zoom + 0.25).min(5.0) as f64));

        let zoom_slider = slider(1.0f64..=5.0, self.zoom as f64, Message::CropZoomChanged)
            .step(0.05)
            .width(Length::Fill)
            .style(slider_style(SUBTEXT));

        let zoom_row = row![zoom_minus, zoom_slider, zoom_plus]
            .spacing(8)
            .align_y(Alignment::Center);

        let button_row = row![
            secondary_button(t("btn_cancel"), Message::CropCancel),
            iced::widget::Space::new().width(Length::Fill),
            primary_button(t("btn_apply"), Message::CropConfirm),
        ]
        .align_y(Alignment::Center);

        // Preview on top, controls below / Vista previa arriba, controles debajo
        let card_width = preview_size + 40.0;
        let modal_card = container(
            column![
                container(preview_interactive)
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .padding(padding(20.0, 20.0, 16.0, 20.0)),
                // Divider / Separador
                container(iced::widget::rule::horizontal(1).style(|_| iced::widget::rule::Style {
                    color: SEPARATOR,
                    radius: 0.0.into(),
                    fill_mode: iced::widget::rule::FillMode::Full,
                    snap: false,
                }))
                .width(Length::Fill)
                .padding(padding(0.0, 0.0, 0.0, 0.0)),
                // Controls / Controles
                container(
                    column![zoom_row, iced::widget::Space::new().height(8), button_row]
                        .spacing(0)
                        .padding(padding(14.0, 20.0, 18.0, 20.0))
                )
                .width(Length::Fill),
            ]
            .spacing(0),
        )
        .width(card_width)
        .style(card_style);

        // Dimmed backdrop and centered card / Fondo oscurecido y tarjeta centrada
        container(modal_card)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(|_| container::Style {
                background: Some(iced::Background::Color(iced::Color::from_rgba8(0, 0, 0, 0.5))),
                ..Default::default()
            })
            .into()
    }
}

// Round crop preview, in memory / Vista previa redonda del recorte, en memoria
fn make_preview_handle(
    rgba: &::image::RgbaImage,
    image_width: u32,
    image_height: u32,
    zoom: f32,
    offset_x: f32,
    offset_y: f32,
) -> Option<image::Handle> {
    let size = PREVIEW_SIZE;
    let short_side = image_width.min(image_height) as f32;
    let crop_size = (short_side / zoom.max(0.1)).max(1.0).min(short_side);
    let crop_pixels = crop_size as u32;

    let max_shift_x = ((image_width as f32 - crop_size) / 2.0).max(0.0);
    let max_shift_y = ((image_height as f32 - crop_size) / 2.0).max(0.0);
    let center_x = image_width as f32 / 2.0 + offset_x * max_shift_x;
    let center_y = image_height as f32 / 2.0 + offset_y * max_shift_y;
    let left = (center_x - crop_size / 2.0)
        .max(0.0)
        .min((image_width.saturating_sub(crop_pixels)) as f32) as u32;
    let top = (center_y - crop_size / 2.0)
        .max(0.0)
        .min((image_height.saturating_sub(crop_pixels)) as f32) as u32;
    let crop_width = crop_pixels.min(image_width - left);
    let crop_height = crop_pixels.min(image_height - top);

    let cropped = ::image::imageops::crop_imm(rgba, left, top, crop_width, crop_height).to_image();
    let cropped_image: ::image::DynamicImage = cropped.into();
    let resized = cropped_image.resize_to_fill(size, size, ::image::imageops::FilterType::Lanczos3);

    let mut pixels = resized.to_rgba8();
    let center = size as f32 / 2.0;
    let radius_squared = center * center;
    for pixel_y in 0..size {
        for pixel_x in 0..size {
            let distance_x = pixel_x as f32 + 0.5 - center;
            let distance_y = pixel_y as f32 + 0.5 - center;
            if distance_x * distance_x + distance_y * distance_y > radius_squared {
                pixels.get_pixel_mut(pixel_x, pixel_y)[3] = 55;
            }
        }
    }
    Some(image::Handle::from_rgba(size, size, pixels.into_raw()))
}
