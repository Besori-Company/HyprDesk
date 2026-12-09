// Migration: moves what HyprDesk 1.0.x wrote in the user's files to our own file.
// Migración: lleva lo que HyprDesk 1.0.x escribió en los ficheros del usuario a nuestro fichero.

use super::provider::Provider;
use super::state::{HyprState, LAYOUT_VERSION, MonitorRule};
use crate::config::{config_dir, hypr_dir};
use regex::Regex;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct Report {
    pub backup: PathBuf,
    pub moved: usize,
}

// Format of a config file, by its extension / Formato de un fichero de config, por su extensión
fn format_of(path: &Path) -> Provider {
    if path.extension().is_some_and(|extension| extension == "lua") {
        Provider::Lua
    } else {
        Provider::Hyprlang
    }
}

fn backup_folder(backup_root: &Path) -> PathBuf {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    backup_root.join(seconds.to_string())
}

// Files 1.0.x chose for monitors and workspace 1 / Ficheros que 1.0.x elegía para monitores y el espacio 1
const WRITTEN_BY_1_0: &[&str] = &[
    "hyprland.conf",
    "monitors.conf",
    "UserConfigs/monitors.conf",
    "UserConfigs/UserSettings.conf",
    "UserConfigs/01-UserDefaults.conf",
    "hyprland.lua",
    "monitors.lua",
    "UserConfigs/monitors.lua",
    "UserConfigs/UserSettings.lua",
    "UserConfigs/01-UserDefaults.lua",
];

struct Patterns {
    monitor_conf: Regex,
    workspace_conf: Regex,
    monitor_lua: Regex,
    workspace_lua: Regex,
    opacity_lua: Regex,
    block_opacity: Regex,
    rule_conf: Regex,
    rule_lua: Regex,
}

impl Patterns {
    fn new() -> Self {
        Self {
            // Only the exact format 1.0.x wrote / Solo el formato exacto que escribía 1.0.x
            monitor_conf: Regex::new(r"^monitor=([^,\s]+),(\d+x\d+@[\d.]+Hz),(-?\d+)x(-?\d+),(\d+\.\d{2}),transform,(\d)$").unwrap(),
            workspace_conf: Regex::new(r"^workspace = 1, monitor:([\w.-]+), default:true$").unwrap(),
            monitor_lua: Regex::new(r#"^hl\.keyword\("monitor", "([^,"\s]+),(\d+x\d+@[\d.]+Hz),(-?\d+)x(-?\d+),(\d+\.\d{2}),transform,(\d)"\)$"#).unwrap(),
            workspace_lua: Regex::new(r#"^hl\.keyword\("workspace", "1, monitor:([\w.-]+), default:true"\)$"#).unwrap(),
            opacity_lua: Regex::new(r#"^hl\.keyword\("decoration:(active|inactive)_opacity", "([\d.]+)"\)$"#).unwrap(),
            block_opacity: Regex::new(r"^  (active|inactive)_opacity = ([\d.]+)$").unwrap(),
            rule_conf: Regex::new(r"^\s*(?:windowrule\s*=\s*match:class\s+\^\(([^)]+)\)\$\s*,\s*opacity\s+([\d.]+)|windowrule(?:v2)?\s*=\s*opacity\s+([\d.]+)(?:\s+[\d.]+)?\s*,\s*class:\^\(([^)]+)\)\$)").unwrap(),
            rule_lua: Regex::new(r#"^\s*hl\.keyword\s*\(\s*"windowrule"\s*,\s*"match:class \^\(([^)]+)\)\$\s*,\s*opacity\s+([\d.]+)"\s*\)"#).unwrap(),
        }
    }
}

fn set_opacity(state: &mut HyprState, key: &str, value: &str) {
    let Ok(opacity) = value.parse::<f64>() else {
        return;
    };
    if key == "active" {
        state.opacity_active = Some(opacity);
    } else {
        state.opacity_inactive = Some(opacity);
    }
}

fn monitor_from(captures: &regex::Captures) -> Option<MonitorRule> {
    Some(MonitorRule {
        name: captures[1].to_string(),
        mode: captures[2].to_string(),
        x: captures[3].parse().ok()?,
        y: captures[4].parse().ok()?,
        scale: captures[5].parse().ok()?,
        transform: captures[6].parse().ok()?,
        mirror: None,
    })
}

// Old include/autostart lines of ours, safe to delete / Líneas antiguas nuestras de include/autostart, seguras de borrar
fn is_old_hook(line: &str) -> bool {
    [
        "# HyprDesk autostart",
        "-- HyprDesk autostart",
        "# HyprDesk per-app opacity",
        "-- HyprDesk per-app opacity",
    ]
    .iter()
    .any(|mark| line.starts_with(mark))
        || (line.contains("hyprdesk-startup.sh") && (line.starts_with("exec-once") || line.starts_with("hl.keyword(")))
        || (line.contains("hyprdesk-opacity.") && (line.starts_with("source") || line.starts_with("dofile(")))
}

// How many lines our Lua autostart takes at `index`, 0 if none / Cuántas líneas ocupa nuestro autostart en Lua en `index`, 0 si no hay
fn lua_autostart_len(lines: &[&str], index: usize) -> usize {
    let line = lines[index].trim();
    if !line.starts_with("hl.on(\"hyprland.start\"") {
        return 0;
    }
    if line.contains("hyprdesk-startup.sh") && line.ends_with("end)") {
        return 1;
    }
    let body = lines.get(index + 1).map_or("", |next| next.trim());
    let close = lines.get(index + 2).map_or("", |next| next.trim());
    let runs_our_script = body.starts_with("hl.exec_cmd(") && body.contains("hyprdesk-startup.sh");
    if line.ends_with("function()") && runs_our_script && close == "end)" {
        return 3;
    }
    0
}

// Text without our autostart lines, None if there were none / Texto sin nuestras líneas de autostart, None si no había
fn without_stray_autostart(text: &str, format: Provider) -> Option<String> {
    let lua = format == Provider::Lua;
    let lines: Vec<&str> = text.lines().collect();
    let mut kept: Vec<&str> = Vec::with_capacity(lines.len());
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index].trim();
        let autostart_lines = if lua {
            lua_autostart_len(&lines, index)
        } else {
            usize::from(line.starts_with("exec-once") && line.contains("hyprdesk-startup.sh"))
        };
        if autostart_lines == 0 {
            kept.push(lines[index]);
            index += 1;
            continue;
        }
        if kept.last().is_some_and(|previous| previous.trim().is_empty()) {
            kept.pop();
        }
        index += autostart_lines;
    }
    if kept.len() == lines.len() {
        return None;
    }
    let mut result = kept.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    Some(result)
}

// A leftover autostart would run the script twice / Un autostart sobrante lanzaría el script dos veces
fn drop_stray_autostart(entry: &Path, backup_root: &Path) -> io::Result<()> {
    let Ok(text) = fs::read_to_string(entry) else {
        return Ok(());
    };
    let Some(clean) = without_stray_autostart(&text, format_of(entry)) else {
        return Ok(());
    };
    let backup = backup_folder(backup_root);
    fs::create_dir_all(&backup)?;
    fs::copy(entry, backup.join(entry.file_name().unwrap_or_default()))?;
    super::config_file::write_atomic(entry, &clean)
}

// Rewritten text and how many entries were moved / Texto reescrito y cuántas entradas se movieron
fn rewrite(text: &str, format: Provider, patterns: &Patterns, state: &mut HyprState) -> (String, usize) {
    let lua = format == Provider::Lua;
    let tag = if lua {
        "-- [HyprDesk → hyprdesk.lua]"
    } else {
        "# [HyprDesk → hyprdesk.conf]"
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut output: Vec<String> = Vec::with_capacity(lines.len());
    let mut moved = 0;
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();

        let hook_lines = if is_old_hook(trimmed) {
            1
        } else if lua {
            lua_autostart_len(&lines, index)
        } else {
            0
        };
        if hook_lines > 0 {
            if output.last().is_some_and(|previous| previous.trim().is_empty()) {
                output.pop();
            }
            moved += 1;
            index += hook_lines;
            continue;
        }

        // decoration block 1.0.x appended / Bloque decoration que añadía 1.0.x
        let is_old_decoration_block =
            !lua && trimmed == "decoration {" && lines.get(index + 2).is_some_and(|line| line.trim() == "}");
        if is_old_decoration_block && let Some(captures) = patterns.block_opacity.captures(lines[index + 1]) {
            set_opacity(state, &captures[1], &captures[2]);
            output.extend(
                lines[index..=index + 2]
                    .iter()
                    .map(|block_line| format!("{tag} {block_line}")),
            );
            moved += 1;
            index += 3;
            continue;
        }

        let imported = if lua {
            if let Some(captures) = patterns.monitor_lua.captures(trimmed) {
                monitor_from(&captures).map(|rule| state.set_monitor(rule)).is_some()
            } else if let Some(captures) = patterns.workspace_lua.captures(trimmed) {
                state.primary = Some(captures[1].to_string());
                true
            } else if let Some(captures) = patterns.opacity_lua.captures(trimmed) {
                set_opacity(state, &captures[1], &captures[2]);
                true
            } else {
                // hl.keyword never existed, any left is ours and broken / hl.keyword nunca existió, lo que quede es nuestro y roto
                trimmed.starts_with("hl.keyword(")
            }
        } else if let Some(captures) = patterns.monitor_conf.captures(trimmed) {
            monitor_from(&captures).map(|rule| state.set_monitor(rule)).is_some()
        } else if let Some(captures) = patterns.workspace_conf.captures(trimmed) {
            state.primary = Some(captures[1].to_string());
            true
        } else {
            false
        };

        if imported {
            output.push(format!("{tag} {line}"));
            moved += 1;
        } else {
            output.push(line.to_string());
        }
        index += 1;
    }
    let mut result = output.join("\n");
    if text.ends_with('\n') {
        result.push('\n');
    }
    (result, moved)
}

// (window class, opacity) rules written by 1.0.x / Reglas (clase de ventana, opacidad) que escribía 1.0.x
fn legacy_rules(text: &str, format: Provider, patterns: &Patterns) -> Vec<(String, f64)> {
    text.lines()
        .filter_map(|line| {
            if format == Provider::Lua {
                let captures = patterns.rule_lua.captures(line)?;
                return Some((captures[1].to_string(), captures[2].parse().ok()?));
            }
            let captures = patterns.rule_conf.captures(line)?;
            let (app, value) = match (captures.get(1), captures.get(2), captures.get(3), captures.get(4)) {
                (Some(app), Some(value), _, _) => (app, value),
                (_, _, Some(value), Some(app)) => (app, value),
                _ => return None,
            };
            Some((app.as_str().to_string(), value.as_str().parse().ok()?))
        })
        .collect()
}

fn lua_files_with_keyword(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_lua = path.extension().is_some_and(|extension| extension == "lua");
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            lua_files_with_keyword(&path, found);
        } else if is_lua && fs::read_to_string(&path).is_ok_and(|text| text.contains("hl.keyword(")) {
            found.push(path);
        }
    }
}

// Imports 1.0.x entries and comments them out, with a backup first / Importa las entradas de 1.0.x y las comenta, con copia de seguridad antes
fn migrate(hypr_config_dir: &Path, backup_root: &Path, state: &mut HyprState) -> io::Result<Option<Report>> {
    let patterns = Patterns::new();
    let mut moved = 0;
    let mut rewrites: Vec<(PathBuf, String)> = Vec::new();
    let mut stale: Vec<PathBuf> = Vec::new();

    for (name, format) in [
        ("hyprdesk-opacity.conf", Provider::Hyprlang),
        ("hyprdesk-opacity.lua", Provider::Lua),
    ] {
        let path = hypr_config_dir.join(name);
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for (app, value) in legacy_rules(&text, format, &patterns) {
            state.set_app_opacity(&app, value);
            moved += 1;
        }
        stale.push(path);
    }

    let mut files: Vec<PathBuf> = WRITTEN_BY_1_0
        .iter()
        .map(|name| hypr_config_dir.join(name))
        .filter(|path| path.is_file())
        .collect();
    let mut with_keyword = Vec::new();
    lua_files_with_keyword(hypr_config_dir, &mut with_keyword);
    for path in with_keyword {
        let is_our_file = path
            .file_name()
            .is_some_and(|name| name == "hyprdesk.lua" || name == "hyprdesk-opacity.lua");
        if !is_our_file && !files.contains(&path) {
            files.push(path);
        }
    }

    for path in files {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let (new_text, moved_here) = rewrite(&text, format_of(&path), &patterns, state);
        if moved_here > 0 {
            rewrites.push((path, new_text));
            moved += moved_here;
        }
    }

    if rewrites.is_empty() && stale.is_empty() {
        return Ok(None);
    }

    let backup = backup_folder(backup_root);
    for path in rewrites.iter().map(|(path, _)| path).chain(stale.iter()) {
        let destination = backup.join(path.strip_prefix(hypr_config_dir).unwrap_or(path));
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(path, &destination)?;
    }
    for (path, text) in &rewrites {
        super::config_file::write_atomic(path, text)?;
    }
    for path in &stale {
        fs::remove_file(path)?;
    }
    Ok(Some(Report { backup, moved }))
}

// On every start: migrate once, then keep file and include in sync / En cada arranque: migra una vez y mantiene fichero e include al día
pub fn on_startup() -> Option<Report> {
    let hypr_config_dir = hypr_dir();
    let state_dir = config_dir();
    let saved = super::state::load_state_from(&state_dir);
    let mut state = saved.clone();
    let mut report = None;
    if state.layout_version < LAYOUT_VERSION {
        match migrate(&hypr_config_dir, &state_dir.join("backups"), &mut state) {
            Ok(result) => {
                report = result;
                state.layout_version = LAYOUT_VERSION;
            }
            Err(_) => return None,
        }
    }

    // Also covers a switch between hyprlang and Lua / También cubre un cambio entre hyprlang y Lua
    let provider = super::provider::detect_provider();
    let file_up_to_date = fs::read_to_string(hypr_config_dir.join(provider.managed_file_name()))
        .is_ok_and(|text| text == super::render::render(provider, &state));
    let include_present = fs::read_to_string(hypr_config_dir.join(provider.main_file_name()))
        .map_or(true, |text| super::config_file::has_include(provider, &text));
    let in_place = if state != saved || !file_up_to_date || !include_present {
        super::commit::commit(
            &hypr_config_dir,
            &state_dir,
            provider,
            &state,
            &[],
            super::hyprctl::Reload::WithMonitors,
            &super::hyprctl::Hyprctl,
        )
        .is_ok()
    } else {
        true
    };

    // Also fixes older installs / También arregla instalaciones antiguas
    if in_place {
        let _ = super::config_file::refresh_inactive_copy(provider, &hypr_config_dir, &state);
    }

    // Only once our file has the autostart, so it is never lost / Solo cuando nuestro fichero ya tiene el autostart, para no perderlo
    if in_place && state.autostart.is_some() {
        let _ = drop_stray_autostart(
            &hypr_config_dir.join(provider.main_file_name()),
            &state_dir.join("backups"),
        );
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hyprdesk-migrate-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("hypr/UserConfigs")).unwrap();
        dir
    }

    // Shaped after a real 1.0.x install / Con la forma de una instalación real de 1.0.x
    const HYPRLAND_CONF: &str = r"source= $HOME/.config/hypr/monitors.conf
workspace = 1, monitor:HDMI-A-2, default:true

# HyprDesk per-app opacity overrides (loaded last to take priority)
source = /home/u/.config/hypr/hyprdesk-opacity.conf

# HyprDesk autostart
exec-once = /home/u/.config/hypr/hyprdesk-startup.sh
";

    const MONITORS_CONF: &str = r"# default Monitor config
#monitor = eDP-1, preferred, auto, 1
monitor = DP-9, preferred, auto, 1
monitor=HDMI-A-1,1920x1080@60.00Hz,0x0,1.00,transform,3
monitor=HDMI-A-2,1920x1080@60.00Hz,-1920x0,1.00,transform,0
";

    const OPACITY_CONF: &str = r"
windowrule = match:class ^(org.gnome.Nautilus)$, opacity 1.00
windowrule = match:class ^(code)$, opacity 1.00
windowrule = match:class ^(org.gnome.Loupe)$, opacity 1.00
windowrule = match:class ^(google-chrome)$, opacity 0.97
windowrule = match:class ^(kitty)$, opacity 0.95
";

    fn install_1_0(root: &Path) -> PathBuf {
        let hypr_config_dir = root.join("hypr");
        fs::write(hypr_config_dir.join("hyprland.conf"), HYPRLAND_CONF).unwrap();
        fs::write(hypr_config_dir.join("monitors.conf"), MONITORS_CONF).unwrap();
        fs::write(hypr_config_dir.join("hyprdesk-opacity.conf"), OPACITY_CONF).unwrap();
        hypr_config_dir
    }

    #[test]
    fn moves_what_1_0_wrote_and_backs_it_up() {
        let root = scratch("conf");
        let hypr_config_dir = install_1_0(&root);
        let mut state = HyprState::default();

        let report = migrate(&hypr_config_dir, &root.join("backups"), &mut state)
            .unwrap()
            .unwrap();

        assert_eq!(report.moved, 12);
        assert_eq!(state.monitors.len(), 2);
        assert_eq!(
            (
                state.monitors[1].name.as_str(),
                state.monitors[1].x,
                state.monitors[1].transform
            ),
            ("HDMI-A-2", -1920, 0)
        );
        assert_eq!(state.monitors[0].transform, 3);
        assert_eq!(state.primary.as_deref(), Some("HDMI-A-2"));
        assert_eq!(state.app_opacity.len(), 5);
        assert!(state.app_opacity.iter().any(|a| a.app == "kitty" && a.active == 0.95));

        assert_eq!(
            fs::read_to_string(hypr_config_dir.join("hyprland.conf")).unwrap(),
            "source= $HOME/.config/hypr/monitors.conf\n# [HyprDesk → hyprdesk.conf] workspace = 1, monitor:HDMI-A-2, default:true\n"
        );
        let monitors = fs::read_to_string(hypr_config_dir.join("monitors.conf")).unwrap();
        assert!(
            monitors.contains("\n#monitor = eDP-1, preferred, auto, 1\nmonitor = DP-9, preferred, auto, 1\n"),
            "{monitors}"
        );
        assert_eq!(
            monitors.matches("# [HyprDesk → hyprdesk.conf] monitor=HDMI-A-").count(),
            2,
            "{monitors}"
        );
        assert!(!hypr_config_dir.join("hyprdesk-opacity.conf").exists());

        assert_eq!(
            fs::read_to_string(report.backup.join("hyprland.conf")).unwrap(),
            HYPRLAND_CONF
        );
        assert_eq!(
            fs::read_to_string(report.backup.join("monitors.conf")).unwrap(),
            MONITORS_CONF
        );
        assert_eq!(
            fs::read_to_string(report.backup.join("hyprdesk-opacity.conf")).unwrap(),
            OPACITY_CONF
        );
    }

    // Left by an older migration: label gone, line still there / Lo que dejó una migración antigua: sin etiqueta, con la línea
    #[test]
    fn stray_autostart_hooks_are_dropped() {
        let lua = "load_module(\"workspaces\")\nhl.on(\"hyprland.start\", function()\n  hl.exec_cmd(\"/home/u/.config/hypr/hyprdesk-startup.sh\")\nend)\n\n-- HyprDesk — keep this last / déjalo al final\npcall(require, \"hyprdesk\")\n";
        let clean = without_stray_autostart(lua, Provider::Lua).unwrap();
        assert_eq!(
            clean,
            "load_module(\"workspaces\")\n\n-- HyprDesk — keep this last / déjalo al final\npcall(require, \"hyprdesk\")\n"
        );
        assert_eq!(without_stray_autostart(&clean, Provider::Lua), None);

        let one_line =
            "hl.on(\"hyprland.start\", function() hl.exec_cmd(\"/home/u/.config/hypr/hyprdesk-startup.sh\") end)\n";
        assert_eq!(without_stray_autostart(one_line, Provider::Lua).as_deref(), Some("\n"));

        // Someone else's hook stays / El enganche de otro se queda
        let theirs = "hl.on(\"hyprland.start\", function()\n  hl.exec_cmd(\"waybar\")\nend)\n";
        assert_eq!(without_stray_autostart(theirs, Provider::Lua), None);

        let conf = "source = a.conf\nexec-once = /home/u/.config/hypr/hyprdesk-startup.sh\nexec-once = waybar\n";
        assert_eq!(
            without_stray_autostart(conf, Provider::Hyprlang).as_deref(),
            Some("source = a.conf\nexec-once = waybar\n")
        );

        // A first migration takes the whole block with its label / Una primera migración se lleva el bloque entero con su etiqueta
        let mut state = HyprState::default();
        let labelled = "load_module(\"workspaces\")\n\n-- HyprDesk autostart\nhl.on(\"hyprland.start\", function()\n  hl.exec_cmd(\"/home/u/.config/hypr/hyprdesk-startup.sh\")\nend)\n";
        let (text, moved) = rewrite(labelled, Provider::Lua, &Patterns::new(), &mut state);
        assert_eq!(text, "load_module(\"workspaces\")\n");
        assert_eq!(moved, 2);
    }

    #[test]
    fn a_second_run_finds_nothing_to_move() {
        let root = scratch("twice");
        let hypr_config_dir = install_1_0(&root);
        let mut state = HyprState::default();
        migrate(&hypr_config_dir, &root.join("backups"), &mut state).unwrap();
        let after_first = state.clone();

        assert!(
            migrate(&hypr_config_dir, &root.join("backups"), &mut state)
                .unwrap()
                .is_none()
        );
        assert_eq!(state, after_first);
    }

    #[test]
    fn lua_leftovers_are_imported_and_disabled() {
        let root = scratch("lua");
        let hypr_config_dir = root.join("hypr");
        fs::write(
            hypr_config_dir.join("hyprland.lua"),
            r#"hl.config({ general = { gaps_in = 5 } })
hl.keyword("monitor", "DP-1,2560x1440@144.00Hz,0x0,1.25,transform,0")
hl.keyword("workspace", "1, monitor:DP-1, default:true")
hl.keyword("decoration:active_opacity", "0.93")

-- HyprDesk autostart
hl.keyword("exec-once", "/home/u/.config/hypr/hyprdesk-startup.sh")

-- HyprDesk per-app opacity overrides
dofile("/home/u/.config/hypr/hyprdesk-opacity.lua")
"#,
        )
        .unwrap();
        fs::write(
            hypr_config_dir.join("UserConfigs/extra.lua"),
            "hl.keyword(\"decoration:inactive_opacity\", \"0.80\")\n",
        )
        .unwrap();
        fs::write(
            hypr_config_dir.join("hyprdesk-opacity.lua"),
            "hl.keyword(\"windowrule\", \"match:class ^(kitty)$, opacity 0.95\")\n",
        )
        .unwrap();
        let mut state = HyprState::default();

        migrate(&hypr_config_dir, &root.join("backups"), &mut state)
            .unwrap()
            .unwrap();

        assert_eq!(state.monitors[0].scale, 1.25);
        assert_eq!(state.primary.as_deref(), Some("DP-1"));
        assert_eq!((state.opacity_active, state.opacity_inactive), (Some(0.93), Some(0.80)));
        assert_eq!(state.app_opacity[0].app, "kitty");
        for file in ["hyprland.lua", "UserConfigs/extra.lua"] {
            let text = fs::read_to_string(hypr_config_dir.join(file)).unwrap();
            assert!(
                !text.lines().any(|l| l.trim_start().starts_with("hl.keyword(")),
                "{file}:\n{text}"
            );
            assert!(
                !text.contains("dofile") && !text.contains("hyprdesk-startup"),
                "{file}:\n{text}"
            );
        }
        assert!(
            fs::read_to_string(hypr_config_dir.join("hyprland.lua"))
                .unwrap()
                .starts_with("hl.config({ general = { gaps_in = 5 } })\n")
        );
    }

    #[test]
    fn only_the_appended_decoration_block_is_moved() {
        let root = scratch("block");
        let hypr_config_dir = root.join("hypr");
        let conf = "decoration {\n  rounding = 10\n}\n\ndecoration {\n  active_opacity = 0.85\n}\n";
        fs::write(hypr_config_dir.join("hyprland.conf"), conf).unwrap();
        let mut state = HyprState::default();

        migrate(&hypr_config_dir, &root.join("backups"), &mut state)
            .unwrap()
            .unwrap();

        assert_eq!(state.opacity_active, Some(0.85));
        let text = fs::read_to_string(hypr_config_dir.join("hyprland.conf")).unwrap();
        assert!(text.starts_with("decoration {\n  rounding = 10\n}\n"), "{text}");
        assert!(
            text.contains("# [HyprDesk → hyprdesk.conf]   active_opacity = 0.85\n"),
            "{text}"
        );
    }

    #[test]
    fn lines_a_person_wrote_are_left_alone() {
        let root = scratch("user");
        let hypr_config_dir = root.join("hypr");
        let conf = "monitor = DP-1, 1920x1080@60, 0x0, 1\nworkspace = 1, monitor:DP-1\nmonitor=DP-2,preferred,auto,1\n";
        fs::write(hypr_config_dir.join("monitors.conf"), conf).unwrap();
        let mut state = HyprState::default();

        assert!(
            migrate(&hypr_config_dir, &root.join("backups"), &mut state)
                .unwrap()
                .is_none()
        );
        assert_eq!(fs::read_to_string(hypr_config_dir.join("monitors.conf")).unwrap(), conf);
        assert_eq!(state, HyprState::default());
    }
}
