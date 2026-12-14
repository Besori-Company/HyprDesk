// About this computer / Información del equipo

use iced::{
    Alignment, Element, Length, Task,
    widget::{column, container, image, row, text},
};

use crate::backend::features::system_info::{self, SystemInfo, disk_gb, gpu_label};
use crate::i18n::{current_language, t};
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;

const LOGO_SIZE: f32 = 72.0;
const LOGO_RADIUS: f32 = 16.0;
const LABEL_WIDTH: f32 = 170.0;
const LABEL_WIDTH_NARROW: f32 = 110.0;
const TABLE_WIDTH: f32 = 560.0;

fn label_width() -> f32 {
    if narrow() { LABEL_WIDTH_NARROW } else { LABEL_WIDTH }
}

#[derive(Debug, Clone)]
pub enum Message {
    Loaded(Box<SystemInfo>),
    CopyReport,
}

#[derive(Default)]
pub struct System {
    info: Option<SystemInfo>,
    // Logo and whether to round it / Logo y si se redondea
    logo: Option<(image::Handle, bool)>,
}

// A new handle on every redraw flickers / Un handle nuevo en cada redibujado parpadea
fn fallback_logo() -> image::Handle {
    static LOGO: std::sync::OnceLock<image::Handle> = std::sync::OnceLock::new();
    LOGO.get_or_init(|| image::Handle::from_bytes(include_bytes!("../../../assets/icons/hyprdesk-ico.png").as_slice()))
        .clone()
}

// Decimal comma in Spanish / Coma decimal en español
fn number(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if current_language() == "es" {
        text.replace('.', ",")
    } else {
        text
    }
}

fn gib(bytes: u64) -> String {
    format!("{} GiB", number(bytes as f64 / 1024f64.powi(3), 1))
}

fn uptime_label(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86400, seconds % 86400 / 3600, seconds % 3600 / 60);
    match (days, hours) {
        (0, 0) => format!("{minutes} min"),
        (0, _) => format!("{hours} h {minutes} min"),
        _ => format!("{days} d {hours} h"),
    }
}

impl System {
    pub fn open(&mut self) -> Task<Message> {
        Task::perform(
            async {
                tokio::task::spawn_blocking(system_info::collect)
                    .await
                    .unwrap_or_default()
            },
            |info| Message::Loaded(Box::new(info)),
        )
    }

    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Loaded(info) => {
                self.logo = info.logo.as_ref().map(|logo| {
                    (
                        image::Handle::from_rgba(logo.size, logo.size, logo.rgba.clone()),
                        logo.square,
                    )
                });
                self.info = Some(*info);
            }
            Message::CopyReport => {
                if let Some(info) = &self.info {
                    shared.toast(t("toast_report_copied"));
                    return iced::clipboard::write(system_info::report(info));
                }
            }
        }
        Task::none()
    }

    // ── View / Vista ─────────────────────────────────────────

    pub fn view(&self) -> Element<'_, Message> {
        let Some(info) = &self.info else {
            return page_content(vec![]);
        };

        let (handle, square) = self.logo.clone().unwrap_or_else(|| (fallback_logo(), false));
        let radius = if square { LOGO_RADIUS } else { 0.0 };
        let logo = image(handle).width(LOGO_SIZE).height(LOGO_SIZE).border_radius(radius);

        let heading = column![
            text(info.distro_name.clone())
                .size(if narrow() { 22 } else { 26 })
                .color(TEXT)
                .font(iced::Font {
                    weight: iced::font::Weight::Bold,
                    ..NUNITO
                }),
            text(format!("{} {}", t("label_version"), info.distro_version))
                .size(13)
                .color(SUBTEXT),
        ]
        .spacing(2);
        let header = aligned(logo.into(), heading.into());

        let mut rows: Vec<Element<_>> = Vec::new();
        if let Some(model) = &info.model {
            rows.push(entry(t("row_model"), model.clone(), None));
        }
        rows.push(entry(t("row_hostname"), info.hostname.clone(), None));

        let mut cpu_detail = vec![
            format!("{} {}", info.cores, t("unit_cores")),
            format!("{} {}", info.threads, t("unit_threads")),
        ];
        if let Some(ghz) = info.max_ghz {
            cpu_detail.push(format!("{} {} GHz", t("label_up_to"), number(ghz, 2)));
        }
        rows.push(entry(t("row_cpu"), info.cpu.clone(), Some(cpu_detail.join(" · "))));

        for gpu in &info.gpus {
            rows.push(entry(t("row_gpu"), gpu_label(gpu), gpu.driver.clone()));
        }
        rows.push(entry(
            t("row_memory"),
            gib(info.memory_total),
            Some(format!("{} {}", gib(info.memory_used), t("detail_in_use"))),
        ));

        let used_percent = if info.disk_total == 0 {
            0
        } else {
            (info.disk_used as f64 / info.disk_total as f64 * 100.0).round() as u64
        };
        let disk_usage = format!("{used_percent} % {}", t("detail_used"));
        match &info.disk {
            Some(disk) => {
                let kind = if disk.ssd { "SSD" } else { "HDD" };
                let name = if disk.model.is_empty() {
                    kind.to_string()
                } else {
                    disk.model.clone()
                };
                rows.push(entry(
                    t("row_disk"),
                    name,
                    Some(format!("{} {kind} · {disk_usage}", disk_gb(disk.size))),
                ));
            }
            None => rows.push(entry(t("row_disk"), disk_gb(info.disk_total), Some(disk_usage))),
        }
        if let Some((percent, charging)) = info.battery {
            let detail = charging.then(|| t("battery_charging"));
            rows.push(entry(t("row_battery"), format!("{percent} %"), detail));
        }
        for (index, monitor) in info.monitors.iter().enumerate() {
            let label = if index == 0 { t("row_monitors") } else { String::new() };
            rows.push(entry(label, monitor.clone(), None));
        }
        rows.push(entry(t("row_kernel"), format!("Linux {}", info.kernel), None));
        let format = if info.lua { "Lua" } else { "hyprlang" };
        rows.push(entry(
            "Hyprland".to_string(),
            info.hyprland.clone().unwrap_or_else(|| "?".into()),
            Some(format!("{} {format}", t("label_config_in"))),
        ));
        rows.push(entry(t("row_uptime"), uptime_label(info.uptime_seconds), None));

        let table = container(column(rows).spacing(10)).width(TABLE_WIDTH);

        let copy = aligned(
            iced::widget::Space::new().into(),
            secondary_button(t("btn_copy_report"), Message::CopyReport),
        );

        let content = column![
            container(header).width(TABLE_WIDTH),
            container(table).padding(padding(18.0, 0.0, 6.0, 0.0)),
            container(copy).width(TABLE_WIDTH),
        ]
        .spacing(12);

        container(content)
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .padding(padding(64.0, 34.0, 30.0, 34.0))
            .into()
    }
}

fn aligned<'a>(left: Element<'a, Message>, right: Element<'a, Message>) -> Element<'a, Message> {
    row![
        container(left).width(label_width()).align_x(Alignment::End),
        container(right).width(Length::Fill),
    ]
    .spacing(14)
    .align_y(Alignment::Center)
    .into()
}

fn entry<'a>(label: String, value: String, detail: Option<String>) -> Element<'a, Message> {
    let mut values = column![text(value).size(13).color(TEXT)].spacing(1);
    if let Some(detail) = detail.filter(|detail| !detail.is_empty()) {
        values = values.push(text(detail).size(12).color(SUBTEXT));
    }
    row![
        container(text(label).size(13).color(TEXT).font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..NUNITO
        }))
        .width(label_width())
        .align_x(Alignment::End),
        values.width(Length::Fill),
    ]
    .spacing(14)
    .into()
}
