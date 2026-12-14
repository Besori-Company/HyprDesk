// Monitors page: drag-and-drop layout and per-monitor settings.
// Página de monitores: disposición arrastrando y ajustes de cada monitor.

mod layout;

use iced::{
    Alignment, Element, Length, Task,
    widget::{canvas, container, pick_list, row, text, text_input},
};

use crate::backend::features::monitors::{
    self as monitors_backend, Monitor, SCALE_PRESETS, TRANSFORMS_EN, TRANSFORMS_ES,
};
use crate::i18n::{current_language, t};
use crate::ui::shared::Shared;
use crate::ui::theme::*;
use crate::ui::widgets::*;
use layout::{MonitorCanvas, Positions};

const DROPDOWN_WIDTH: f32 = 220.0;

// Largest coordinate Hyprland accepts / Coordenada más grande que acepta Hyprland
const MAX_COORDINATE: i32 = 32767;

#[derive(Debug, Clone)]
pub enum Message {
    CanvasSelected(String),
    Moved(String, i32, i32),
    Selected(usize),
    ModeChanged(String),
    ScaleChanged(usize),
    TransformChanged(usize),
    MirrorChanged(Option<String>),
    XChanged(String),
    YChanged(String),
    Apply,
    SetPrimary,
}

// The monitor as it was, for revert / El monitor como estaba, para revertir
struct MonitorConfirm {
    monitor_name: String,
    old_mode: String,
    old_x: i32,
    old_y: i32,
    old_scale: f64,
    old_transform: u32,
    old_mirror: Option<String>,
}

pub struct Monitors {
    monitors: Vec<Monitor>,
    selected: usize,
    // Positions after dragging, before applying / Posiciones tras arrastrar, antes de aplicar
    positions: Positions,
    // Settings form of the selected monitor / Formulario del monitor seleccionado
    mode: String,
    scale_index: usize,
    transform_index: usize,
    mirror: Option<String>,
    x_input: String,
    y_input: String,
    confirm: Option<MonitorConfirm>,
    primary: Option<String>,
}

// Keeps digits and the sign, capped at MAX_COORDINATE / Deja dígitos y signo, con tope en MAX_COORDINATE
fn sanitize_coordinate(input: &str) -> String {
    let negative = input.starts_with('-');
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    let significant = digits.trim_start_matches('0');
    let too_large = significant.len() > 5 || significant.parse::<i32>().is_ok_and(|v| v > MAX_COORDINATE);
    let digits = if too_large { MAX_COORDINATE.to_string() } else { digits };
    if negative { format!("-{digits}") } else { digits }
}

fn positions_of(monitors: &[Monitor]) -> Positions {
    monitors
        .iter()
        .map(|monitor| (monitor.name.clone(), (monitor.x, monitor.y)))
        .collect()
}

impl Monitors {
    pub fn new() -> Self {
        let monitors = monitors_backend::connected_monitors();
        let positions = positions_of(&monitors);
        let mut page = Self {
            monitors,
            selected: 0,
            positions,
            mode: String::new(),
            scale_index: 2,
            transform_index: 0,
            mirror: None,
            x_input: "0".into(),
            y_input: "0".into(),
            confirm: None,
            primary: monitors_backend::primary_monitor_name(),
        };
        page.select(0);
        page
    }

    // Reads the monitors again, keeping the selected one / Vuelve a leer los monitores, manteniendo el elegido
    fn reload(&mut self) {
        let selected_name = self.monitors.get(self.selected).map(|monitor| monitor.name.clone());
        self.monitors = monitors_backend::connected_monitors();
        self.positions = positions_of(&self.monitors);
        let index = selected_name
            .and_then(|name| self.monitors.iter().position(|monitor| monitor.name == name))
            .unwrap_or(0);
        self.select(index);
    }

    // Monitors it can mirror, never another mirror / Monitores que puede replicar, nunca otra réplica
    fn mirror_sources(&self) -> Vec<String> {
        let Some(current) = self.monitors.get(self.selected) else {
            return Vec::new();
        };
        let mirrored_by_others = self
            .monitors
            .iter()
            .any(|other| other.mirror_source().as_deref() == Some(current.name.as_str()));
        if mirrored_by_others {
            return Vec::new();
        }
        self.monitors
            .iter()
            .filter(|other| other.name != current.name && other.mirror_source().is_none())
            .map(|other| other.name.clone())
            .collect()
    }

    // Fills the form with the chosen monitor / Rellena el formulario con el monitor elegido
    fn is_selected(&self, name: &str) -> bool {
        self.monitors
            .get(self.selected)
            .is_some_and(|monitor| monitor.name == name)
    }

    fn select(&mut self, index: usize) {
        self.selected = index;
        if let Some(monitor) = self.monitors.get(index) {
            self.mode = monitors_backend::current_mode(monitor);
            self.scale_index = monitors_backend::closest_scale_index(monitor.scale) as usize;
            self.transform_index = monitor.transform as usize;
            self.mirror = monitor.mirror_source();
            let (x, y) = self
                .positions
                .get(&monitor.name)
                .copied()
                .unwrap_or((monitor.x, monitor.y));
            self.x_input = x.to_string();
            self.y_input = y.to_string();
        }
    }

    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::CanvasSelected(name) => {
                if let Some(index) = self.monitors.iter().position(|monitor| monitor.name == name) {
                    self.select(index);
                }
            }
            Message::Moved(name, x, y) => {
                self.positions.insert(name.clone(), (x, y));
                if self.is_selected(&name) {
                    self.x_input = x.to_string();
                    self.y_input = y.to_string();
                }
            }
            Message::Selected(index) => self.select(index),
            Message::ModeChanged(mode) => self.mode = mode,
            Message::ScaleChanged(index) => self.scale_index = index,
            Message::TransformChanged(index) => self.transform_index = index,
            Message::MirrorChanged(source) => self.mirror = source,
            Message::XChanged(text) => self.x_input = sanitize_coordinate(&text),
            Message::YChanged(text) => self.y_input = sanitize_coordinate(&text),
            Message::Apply => self.apply(shared),
            Message::SetPrimary => {
                if let Some(monitor) = self.monitors.get(self.selected) {
                    let name = monitor.name.clone();
                    match monitors_backend::set_primary_monitor(&name) {
                        Ok(()) => {
                            self.primary = Some(name);
                            shared.refresh_conflicts();
                            shared.toast(t("toast_primary_set"));
                        }
                        Err(error) => shared.toast_error("toast_monitor_failed", &error),
                    }
                }
            }
        }
        Task::none()
    }

    fn apply(&mut self, shared: &mut Shared) {
        let Some(monitor) = self.monitors.get(self.selected) else {
            return;
        };
        let name = monitor.name.clone();
        let old_mode = monitors_backend::current_mode(monitor);
        let (old_x, old_y, old_scale, old_transform) = (monitor.x, monitor.y, monitor.scale, monitor.transform as u32);
        let old_mirror = monitor.mirror_source();
        let new_mirror = self.mirror.clone();

        let movable = self.monitors.len() > 1 && self.mirror.is_none();
        let new_x = if movable { self.x_input.parse::<i32>().unwrap_or(old_x) } else { old_x };
        let new_y = if movable { self.y_input.parse::<i32>().unwrap_or(old_y) } else { old_y };
        let new_scale = SCALE_PRESETS[self.scale_index.min(SCALE_PRESETS.len().saturating_sub(1))];
        let new_transform = self.transform_index as u32;

        // Check overlap with the new size / Comprobar solapes con el tamaño nuevo
        let mut preview_layout = self.monitors.clone();
        if let Some(preview) = preview_layout.get_mut(self.selected) {
            if let Some((width, height)) = monitors_backend::mode_size(&self.mode) {
                preview.width = width;
                preview.height = height;
            }
            preview.scale = new_scale;
            preview.transform = new_transform as i32;
        }
        // A mirror has no place of its own / Una réplica no ocupa sitio propio
        let clashes = if new_mirror.is_some() {
            Vec::new()
        } else {
            monitors_backend::overlapping_monitors(&preview_layout, &self.positions, &name, new_x, new_y)
        };
        if !clashes.is_empty() {
            shared.toast(t("toast_monitor_overlap").replace("{}", &clashes.join(", ")));
            return;
        }

        // Save all monitors, so the file has the full layout / Se guardan todos, así el fichero tiene la disposición completa
        let mut rules = vec![monitors_backend::monitor_rule(
            &name,
            &self.mode,
            (new_x, new_y),
            new_scale,
            new_transform,
            new_mirror,
        )];
        rules.extend(self.monitors.iter().filter(|other| other.name != name).map(|other| {
            let (x, y) = self.positions.get(&other.name).copied().unwrap_or((other.x, other.y));
            monitors_backend::monitor_rule(
                &other.name,
                &monitors_backend::current_mode(other),
                (x, y),
                other.scale,
                other.transform as u32,
                other.mirror_source(),
            )
        }));

        match monitors_backend::apply_monitor_rules(rules) {
            Ok(()) => {
                self.positions.insert(name.clone(), (new_x, new_y));
                shared.refresh_conflicts();
                self.confirm = Some(MonitorConfirm {
                    monitor_name: name,
                    old_mode,
                    old_x,
                    old_y,
                    old_scale,
                    old_transform,
                    old_mirror,
                });
                shared.start_countdown();
            }
            Err(error) => shared.toast_error("toast_monitor_failed", &error),
        }
    }

    // ── Keep / revert / Mantener / revertir ──────────────────

    pub fn pending_labels(&self) -> Vec<String> {
        self.confirm.iter().map(|_| t("confirm_monitor")).collect()
    }

    pub fn keep(&mut self, shared: &mut Shared) {
        if self.confirm.take().is_some() {
            self.reload();
            shared.toast(t("toast_monitor_applied"));
        }
    }

    pub fn revert(&mut self, shared: &mut Shared) {
        let Some(pending) = self.confirm.take() else {
            return;
        };
        let _ = monitors_backend::apply_monitor_rules(vec![monitors_backend::monitor_rule(
            &pending.monitor_name,
            &pending.old_mode,
            (pending.old_x, pending.old_y),
            pending.old_scale,
            pending.old_transform,
            pending.old_mirror,
        )]);
        self.reload();
        shared.toast(t("toast_monitor_reverted"));
    }

    // ── View / Vista ─────────────────────────────────────────

    pub fn view<'a>(&'a self, shared: &'a Shared) -> Element<'a, Message> {
        if self.monitors.is_empty() {
            return page_content(vec![
                page_title(t("title_monitors")),
                card(
                    None::<&str>,
                    vec![info_row(
                        Icon::Warning,
                        t("monitor_no_signal"),
                        None::<&str>,
                        AMBER,
                        None,
                    )],
                ),
            ]);
        }

        let selected_name = self
            .monitors
            .get(self.selected)
            .map(|monitor| monitor.name.clone())
            .unwrap_or_default();

        // Mirrors sit on top of their source, so they stay out / Las réplicas van encima de su origen, así que quedan fuera
        let layout_canvas = canvas(MonitorCanvas {
            monitors: self
                .monitors
                .iter()
                .filter(|monitor| monitor.mirror_source().is_none())
                .cloned()
                .collect(),
            positions: self.positions.clone(),
            selected: selected_name.clone(),
        })
        .width(Length::Fill)
        .height(190);

        let mut elements: Vec<Element<_>> = vec![
            page_title(t("title_monitors")),
            card(
                None::<&str>,
                vec![container(layout_canvas).padding(6).width(Length::Fill).into()],
            ),
        ];

        if let Some(monitor) = self.monitors.get(self.selected) {
            elements.push(self.monitor_settings(shared, monitor, &selected_name));
        }

        page_content(elements)
    }

    fn monitor_settings<'a>(
        &'a self,
        shared: &'a Shared,
        monitor: &'a Monitor,
        selected_name: &str,
    ) -> Element<'a, Message> {
        let mut rows: Vec<Element<_>> = Vec::new();

        // Only when there is more than one / Solo si hay más de uno
        if self.monitors.len() > 1 {
            let labels: Vec<String> = self
                .monitors
                .iter()
                .enumerate()
                .map(|(index, monitor)| format!("{}. {}", index + 1, monitor.name))
                .collect();
            let picker = index_dropdown(labels, Some(self.selected), 0, Message::Selected);
            rows.push(info_row(
                Icon::Monitor,
                t("nav_monitors"),
                None::<&str>,
                ACCENT,
                Some(picker),
            ));
            rows.push(card_separator());
        }

        // Resolution and refresh rate / Resolución y frecuencia
        let mode_labels: Vec<String> = monitor
            .available_modes
            .iter()
            .map(|mode| monitors_backend::mode_label(mode))
            .collect();
        let current_mode = monitor
            .available_modes
            .iter()
            .position(|mode| *mode == self.mode)
            .unwrap_or_else(|| {
                let native = format!("{}x{}@", monitor.width, monitor.height);
                monitor
                    .available_modes
                    .iter()
                    .position(|mode| mode.starts_with(&native))
                    .unwrap_or(0)
            });
        let modes = monitor.available_modes.clone();
        let mode_dropdown = index_dropdown(mode_labels, Some(current_mode), 0, move |index| {
            Message::ModeChanged(modes.get(index).cloned().unwrap_or_default())
        });

        // Scale / Escala
        let scale_labels: Vec<String> = SCALE_PRESETS
            .iter()
            .map(|scale| {
                if *scale == scale.floor() {
                    format!("{}×", *scale as i64)
                } else {
                    format!("{scale}×")
                }
            })
            .collect();
        let scale_dropdown = index_dropdown(scale_labels, Some(self.scale_index), 2, Message::ScaleChanged);

        // Orientation / Orientación
        let transforms: &[&str] = if current_language() == "es" {
            TRANSFORMS_ES
        } else {
            TRANSFORMS_EN
        };
        let transform_labels: Vec<String> = transforms.iter().map(|label| label.to_string()).collect();
        let transform_dropdown = index_dropdown(
            transform_labels,
            Some(self.transform_index),
            0,
            Message::TransformChanged,
        );

        // Position / Posición
        // With a single screen the position stays put / Con una sola pantalla la posición no se cambia
        let movable = self.monitors.len() > 1 && self.mirror.is_none();
        let coordinate_input = |label: &'static str, value: &'a str, on_input: fn(String) -> Message| {
            row![
                text(label).size(12).color(SUBTEXT),
                text_input("0", value)
                    .on_input_maybe(movable.then_some(on_input))
                    .on_submit(Message::Apply)
                    .width(80)
                    .style(input_style)
                    .padding(padding(6.0, 10.0, 6.0, 10.0)),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
        };
        let position_inputs = row![
            coordinate_input("X", &self.x_input, Message::XChanged),
            coordinate_input("Y", &self.y_input, Message::YChanged),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        // Primary / Principal
        let is_primary = self.primary.as_deref() == Some(selected_name);
        let primary_control = if is_primary {
            chip_label(t("chip_primary"), AMBER)
        } else {
            secondary_button(t("btn_set_primary"), Message::SetPrimary)
        };

        rows.extend([
            info_row(
                Icon::Grid,
                t("section_resolution"),
                None::<&str>,
                ACCENT,
                Some(mode_dropdown),
            ),
            card_separator(),
            info_row(
                Icon::Expand,
                t("section_scale"),
                None::<&str>,
                ACCENT,
                Some(scale_dropdown),
            ),
            card_separator(),
            info_row(
                Icon::Rotate,
                t("section_orientation"),
                None::<&str>,
                ACCENT,
                Some(transform_dropdown),
            ),
            card_separator(),
        ]);

        // Mirror, with a choice only when there is another monitor / Replicar, con opción solo si hay otro monitor
        let sources = self.mirror_sources();
        if !sources.is_empty() || self.mirror.is_some() {
            let mut options: Vec<Option<String>> = vec![None];
            options.extend(sources.into_iter().map(Some));
            if self.mirror.is_some() && !options.contains(&self.mirror) {
                options.push(self.mirror.clone());
            }
            let labels: Vec<String> = options
                .iter()
                .map(|option| option.clone().unwrap_or_else(|| t("mirror_off")))
                .collect();
            let current = options.iter().position(|option| *option == self.mirror);
            let mirror_dropdown = index_dropdown(labels, current, 0, move |index| {
                Message::MirrorChanged(options.get(index).cloned().flatten())
            });
            rows.extend([
                info_row(
                    Icon::Eye,
                    t("section_mirror"),
                    Some(t("row_mirror_sub")),
                    ACCENT,
                    Some(mirror_dropdown),
                ),
                card_separator(),
            ]);
        }

        rows.extend([
            info_row(
                Icon::Move,
                t("section_position"),
                None::<&str>,
                ACCENT,
                Some(position_inputs.into()),
            ),
            card_separator(),
            info_row_compact(Icon::Star, t("row_primary"), None::<&str>, AMBER, Some(primary_control)),
        ]);
        // The user's config overrides workspace 1 / La config del usuario pisa el espacio 1
        if shared.conflicts.primary {
            rows.push(card_separator());
            rows.push(info_row(
                Icon::Warning,
                t("row_overridden"),
                Some(t("row_overridden_sub")),
                AMBER,
                None,
            ));
        }

        rows.push(card_separator());
        rows.push(
            container(row![
                iced::widget::space::horizontal(),
                primary_button(t("btn_apply_monitor"), Message::Apply),
            ])
            .padding(padding(10.0, 16.0, 10.0, 16.0))
            .width(Length::Fill)
            .into(),
        );

        card(None::<&str>, rows)
    }
}

// Dropdown that sends the index of the chosen label / Desplegable que envía el índice de la opción elegida
fn index_dropdown<'a>(
    labels: Vec<String>,
    selected: Option<usize>,
    fallback: usize,
    on_select: impl Fn(usize) -> Message + 'a,
) -> Element<'a, Message> {
    let current = selected.and_then(|index| labels.get(index).cloned());
    let options = labels.clone();
    pick_list(labels, current, move |chosen: String| {
        on_select(options.iter().position(|label| *label == chosen).unwrap_or(fallback))
    })
    .width(DROPDOWN_WIDTH.min(control_room()))
    .style(pick_list_style)
    .menu_style(menu_style)
    .into()
}

#[cfg(test)]
mod tests {
    use super::sanitize_coordinate;

    #[test]
    fn strips_letters_and_keeps_the_sign() {
        assert_eq!(sanitize_coordinate("19a20"), "1920");
        assert_eq!(sanitize_coordinate("-1080"), "-1080");
        assert_eq!(sanitize_coordinate("abc"), "");
        assert_eq!(sanitize_coordinate("-"), "-");
    }

    #[test]
    fn caps_at_the_screen_space_limit() {
        assert_eq!(sanitize_coordinate("99999"), "32767");
        assert_eq!(sanitize_coordinate("-99999"), "-32767");
        assert_eq!(sanitize_coordinate("123456789012"), "32767");
        assert_eq!(sanitize_coordinate("32767"), "32767");
    }
}
