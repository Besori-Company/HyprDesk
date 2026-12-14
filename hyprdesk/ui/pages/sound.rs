// Sound page / Página de sonido

use std::collections::HashMap;
use std::time::Duration;

use iced::widget::{column, container, row, slider};
use iced::{Alignment, Element, Length, Task};

use crate::backend::features::sound::{self, Kind, Mixer};
use crate::i18n::t;
use crate::ui::background::blocking;
use crate::ui::debounced::after;
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;

const DELAY: Duration = Duration::from_millis(80);
pub const REFRESH: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    Device(Kind),
    Stream(u32),
}

#[derive(Debug, Clone)]
pub enum Message {
    Refresh,
    Loaded(Result<Option<Mixer>, String>),
    Default(Kind, usize),
    Volume(Target, f64),
    ApplyVolume(Target, u64),
    Mute(Target, bool),
    Done(Result<(), String>),
}

#[derive(Default)]
pub struct Sound {
    // Inner None means no sound server / El None interior indica que no hay servidor de sonido
    mixer: Option<Option<Mixer>>,
    loading: bool,
    // Sliders being moved / Deslizadores en movimiento
    moving: HashMap<Target, u64>,
    stamp: u64,
}

impl Sound {
    pub fn open(&mut self) -> Task<Message> {
        if self.loading {
            return Task::none();
        }
        self.loading = true;
        blocking(|| Ok(sound::read()), Message::Loaded)
    }

    fn mixer_mut(&mut self) -> Option<&mut Mixer> {
        self.mixer.as_mut()?.as_mut()
    }

    fn level(mixer: &Mixer, target: Target) -> Option<(u32, bool)> {
        match target {
            Target::Device(kind) => mixer.default_device(kind).map(|device| (device.volume, device.muted)),
            Target::Stream(index) => mixer
                .streams
                .iter()
                .find(|stream| stream.index == index)
                .map(|stream| (stream.volume, stream.muted)),
        }
    }

    fn set_level(mixer: &mut Mixer, target: Target, volume: Option<u32>, muted: Option<bool>) {
        let (current_volume, current_muted) = match target {
            Target::Device(kind) => {
                let name = mixer.default_name(kind).to_string();
                let devices = match kind {
                    Kind::Output => &mut mixer.outputs,
                    Kind::Input => &mut mixer.inputs,
                };
                match devices.iter_mut().find(|device| device.name == name) {
                    Some(device) => (&mut device.volume, &mut device.muted),
                    None => return,
                }
            }
            Target::Stream(index) => match mixer.streams.iter_mut().find(|stream| stream.index == index) {
                Some(stream) => (&mut stream.volume, &mut stream.muted),
                None => return,
            },
        };
        if let Some(volume) = volume {
            *current_volume = volume;
        }
        if let Some(muted) = muted {
            *current_muted = muted;
        }
    }

    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Refresh => return self.open(),
            Message::Loaded(result) => {
                self.loading = false;
                let mut fresh = result.ok().flatten();
                // A refresh must not move a slider in use / Refrescar no debe mover un deslizador en uso
                if let (Some(fresh), Some(Some(old))) = (fresh.as_mut(), &self.mixer) {
                    for target in self.moving.keys() {
                        if let Some((volume, _)) = Self::level(old, *target) {
                            Self::set_level(fresh, *target, Some(volume), None);
                        }
                    }
                }
                self.mixer = Some(fresh);
            }
            Message::Default(kind, index) => {
                let Some(mixer) = self.mixer_mut() else {
                    return Task::none();
                };
                let Some(name) = mixer.devices(kind).get(index).map(|device| device.name.clone()) else {
                    return Task::none();
                };
                match kind {
                    Kind::Output => mixer.default_output = name.clone(),
                    Kind::Input => mixer.default_input = name.clone(),
                }
                return blocking(move || sound::set_default(kind, &name), Message::Done);
            }
            Message::Volume(target, value) => {
                let Some(mixer) = self.mixer_mut() else {
                    return Task::none();
                };
                Self::set_level(mixer, target, Some(value.round() as u32), None);
                self.stamp = self.stamp.wrapping_add(1);
                self.moving.insert(target, self.stamp);
                return after(DELAY, Message::ApplyVolume(target, self.stamp));
            }
            Message::ApplyVolume(target, stamp) => {
                if self.moving.get(&target) != Some(&stamp) {
                    return Task::none();
                }
                self.moving.remove(&target);
                let Some(Some(mixer)) = &self.mixer else {
                    return Task::none();
                };
                let Some((volume, _)) = Self::level(mixer, target) else {
                    return Task::none();
                };
                let name = match target {
                    Target::Device(kind) => mixer.default_name(kind).to_string(),
                    Target::Stream(_) => String::new(),
                };
                return blocking(
                    move || match target {
                        Target::Device(kind) => sound::set_volume(kind, &name, volume),
                        Target::Stream(index) => sound::set_stream_volume(index, volume),
                    },
                    Message::Done,
                );
            }
            Message::Mute(target, muted) => {
                let Some(mixer) = self.mixer_mut() else {
                    return Task::none();
                };
                Self::set_level(mixer, target, None, Some(muted));
                let name = match target {
                    Target::Device(kind) => mixer.default_name(kind).to_string(),
                    Target::Stream(_) => String::new(),
                };
                return blocking(
                    move || match target {
                        Target::Device(kind) => sound::set_mute(kind, &name, muted),
                        Target::Stream(index) => sound::set_stream_mute(index, muted),
                    },
                    Message::Done,
                );
            }
            Message::Done(result) => {
                if let Err(error) = result {
                    shared.toast_error("toast_sound_failed", &error);
                    return self.open();
                }
            }
        }
        Task::none()
    }

    // ── View / Vista ─────────────────────────────────────────

    pub fn view(&self) -> Element<'_, Message> {
        let mut sections = vec![page_title(t("nav_sound"))];
        match &self.mixer {
            None => {}
            Some(None) => sections.push(card(
                None::<String>,
                vec![info_row(Icon::Warning, t("sound_missing"), None::<String>, AMBER, None)],
            )),
            Some(Some(mixer)) => {
                sections.push(device_card(mixer, Kind::Output));
                if !mixer.inputs.is_empty() {
                    sections.push(device_card(mixer, Kind::Input));
                }
                sections.push(apps_card(mixer));
            }
        }
        page_content(sections)
    }
}

fn volume_control<'a>(
    title: String,
    volume: u32,
    muted: bool,
    max: f64,
    target: Target,
    kind: Kind,
) -> Element<'a, Message> {
    let icon = match (kind, muted) {
        (_, true) => Icon::VolumeOff,
        (Kind::Output, false) => Icon::Volume,
        (Kind::Input, false) => Icon::Mic,
    };
    let color = if muted { SUBTEXT } else { ACCENT };
    let trailing = row![
        value_badge(format!("{volume} %"), color),
        icon_button(icon, color, Message::Mute(target, !muted)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let control = slider(0.0..=max, (volume as f64).min(max), move |value| {
        Message::Volume(target, value)
    })
    .step(1.0)
    .width(Length::Fill)
    .style(slider_style(color));
    column![
        info_row(icon, title, None::<String>, color, Some(trailing.into())),
        slider_row(control),
    ]
    .into()
}

fn device_card(mixer: &Mixer, kind: Kind) -> Element<'_, Message> {
    let devices = mixer.devices(kind);
    let selected = devices
        .iter()
        .position(|device| device.name == mixer.default_name(kind));
    let labels = devices.iter().map(|device| device.label.clone()).collect();
    let (section, picker) = match kind {
        Kind::Output => ("section_output", "row_output_device"),
        Kind::Input => ("section_input", "row_input_device"),
    };
    let devices_list = dropdown(labels, selected, 300.0, move |index| Message::Default(kind, index));
    let mut rows = if narrow() {
        vec![
            info_row(Icon::Volume, t(picker), None::<String>, ACCENT, None),
            container(devices_list).padding(padding(0.0, 16.0, 12.0, 16.0)).into(),
        ]
    } else {
        vec![info_row(
            Icon::Volume,
            t(picker),
            None::<String>,
            ACCENT,
            Some(devices_list),
        )]
    };
    if let Some(device) = mixer.default_device(kind) {
        rows.push(card_separator());
        rows.push(volume_control(
            t("row_volume"),
            device.volume,
            device.muted,
            100.0,
            Target::Device(kind),
            kind,
        ));
    }
    card(Some(t(section)), rows)
}

fn apps_card(mixer: &Mixer) -> Element<'_, Message> {
    let mut rows = Vec::new();
    for (position, stream) in mixer.streams.iter().enumerate() {
        if position > 0 {
            rows.push(card_separator());
        }
        rows.push(volume_control(
            stream.app.clone(),
            stream.volume,
            stream.muted,
            150.0,
            Target::Stream(stream.index),
            Kind::Output,
        ));
    }
    if rows.is_empty() {
        rows.push(info_row(Icon::Info, t("sound_no_apps"), None::<String>, SUBTEXT, None));
    }
    card(Some(t("section_apps")), rows)
}
