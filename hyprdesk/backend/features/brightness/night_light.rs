// Screen gamma: night light, and brightness when there is no backlight.
// Uses hyprsunset, our own daemon or wlsunset (gammastep/redshift outside Wayland).
// Gamma de pantalla: luz nocturna, y brillo cuando no hay retroiluminación.
// Usa hyprsunset, nuestro propio daemon o wlsunset (gammastep/redshift fuera de Wayland).

use super::gamma_daemon;

use super::has_backlight;
use crate::backend::common::system::{
    debug_log, file_name, find_in_path, is_hyprland, is_wayland, open_debug_log, parse_environ, same_session,
    session_environment, wait_in_background, wait_until_exited,
};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{OnceLock, mpsc};
use std::time::Duration;

// Daylight white, no color change / Blanco de día, sin cambio de color
pub const NEUTRAL_TEMP_K: u32 = 6500;

pub fn gamma_tool() -> Option<String> {
    if is_hyprland() {
        // Our daemon goes before wlsunset, which must restart to change / Nuestro daemon va antes que wlsunset, que tiene que reiniciarse
        find_in_path("hyprsunset")
            .or_else(hyprdesk_binary)
            .or_else(|| find_in_path("wlsunset"))
    } else if !is_wayland() {
        find_in_path("gammastep").or_else(|| find_in_path("redshift"))
    } else {
        None
    }
}

fn hyprdesk_binary() -> Option<String> {
    // After an update the kernel adds " (deleted)" / Tras una actualización el kernel añade " (deleted)"
    let path = std::env::current_exe().ok()?.display().to_string();
    let path = path.strip_suffix(" (deleted)").unwrap_or(&path);
    path.ends_with("/hyprdesk").then(|| path.to_string())
}

pub fn night_tool_available() -> bool {
    gamma_tool().is_some()
}

// Only stops daemons of this session / Solo para los daemons de esta sesión
fn stop_gamma_daemons() {
    const DAEMON_NAMES: [&str; 4] = ["hyprsunset", "gammastep", "wlsunset", "redshift"];
    gamma_daemon::stop();
    let own_environment = session_environment();
    let mut stopped = Vec::new();
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return;
    };
    for entry in processes.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        let command_name = std::fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
        if !DAEMON_NAMES.contains(&command_name.trim()) {
            continue;
        }
        let environ = std::fs::read(entry.path().join("environ")).unwrap_or_default();
        if same_session(&own_environment, &parse_environ(&environ)) {
            let _ = Command::new("kill").arg(pid.to_string()).output();
            stopped.push(pid);
        }
    }
    wait_until_exited(&stopped);
}

// Our daemon failed this run, wlsunset is used instead / Nuestro daemon falló en esta ejecución, se usa wlsunset
static NIGHT_DAEMON_UNAVAILABLE: AtomicBool = AtomicBool::new(false);

// Nothing could apply the last values / Nada pudo aplicar los últimos valores
static GAMMA_FAILED: AtomicBool = AtomicBool::new(false);

// True once per failure, so the UI can warn / True una vez por fallo, para que la UI avise
pub fn take_gamma_failure() -> bool {
    GAMMA_FAILED.swap(false, Ordering::Relaxed)
}

fn apply_gamma(brightness_percent: u32, temperature: u32) {
    GAMMA_FAILED.store(false, Ordering::Relaxed);
    match gamma_tool() {
        Some(tool) => apply_gamma_with(&tool, brightness_percent, temperature),
        None => debug_log("gamma_tool() = None — no tool found"),
    }
}

fn apply_gamma_with(tool: &str, brightness_percent: u32, temperature: u32) {
    let brightness_factor = (brightness_percent as f64 / 100.0).clamp(0.1, 1.0);
    debug_log(&format!(
        "apply_gamma: tool={tool} brightness={brightness_percent} temp={temperature}"
    ));

    match file_name(tool) {
        "gammastep" | "redshift" => {
            stop_gamma_daemons();
            let _ = Command::new(tool)
                .args([
                    "-P",
                    "-O",
                    &temperature.to_string(),
                    "-b",
                    &format!("{brightness_factor:.2}:{brightness_factor:.2}"),
                ])
                .output();
        }
        "hyprsunset" => apply_with_hyprsunset(tool, brightness_percent, temperature),
        "wlsunset" => {
            stop_gamma_daemons();
            // Neutral light needs no daemon / La luz neutra no necesita daemon
            if temperature >= NEUTRAL_TEMP_K {
                return;
            }
            // wlsunset needs -t below -T; -T is the real value / wlsunset necesita -t por debajo de -T; -T es el valor real
            let low = temperature.saturating_sub(1).max(1);
            // Log to a file, never a pipe: it outlives HyprDesk / Log a fichero, nunca a tubería: vive más que HyprDesk
            let stderr = open_debug_log().map_or_else(|_| Stdio::null(), Stdio::from);
            wait_in_background(
                Command::new(tool)
                    .args(["-t", &low.to_string(), "-T", &temperature.to_string()])
                    .envs(session_environment())
                    .stdout(Stdio::null())
                    .stderr(stderr)
                    .spawn(),
            );
        }
        "hyprdesk" => apply_with_night_daemon(tool, brightness_percent, temperature),
        _ => {}
    }
}

fn apply_with_hyprsunset(tool: &str, brightness_percent: u32, temperature: u32) {
    let environment = session_environment();
    let signature = environment
        .get("HYPRLAND_INSTANCE_SIGNATURE")
        .cloned()
        .unwrap_or_default();
    let runtime_dir = environment.get("XDG_RUNTIME_DIR").cloned().unwrap_or_default();
    let socket = format!("{runtime_dir}/hypr/{signature}/.hyprsunset.sock");
    let mut applied_over_ipc = false;

    // First try the running hyprsunset / Primero se prueba con el hyprsunset que ya corre
    let hyprsunset_running = !signature.is_empty() && std::path::Path::new(&socket).exists();
    if let Some(hyprctl) = find_in_path("hyprctl").filter(|_| hyprsunset_running) {
        debug_log(&format!("  IPC path: hyprctl hyprsunset temperature {temperature}"));
        let send = |args: &[&str]| {
            Command::new(&hyprctl)
                .args(args)
                .envs(&environment)
                .output()
                .is_ok_and(|output| output.status.success())
        };
        let temperature_set = send(&["hyprsunset", "temperature", &temperature.to_string()]);
        let gamma_set = send(&["hyprsunset", "gamma", &brightness_percent.to_string()]);
        applied_over_ipc = temperature_set && gamma_set;
        debug_log(&format!("  IPC result: ok={applied_over_ipc}"));
    }

    if !applied_over_ipc {
        debug_log(&format!(
            "  fallback: kill + hyprsunset -t {temperature} -g {brightness_percent}"
        ));
        stop_gamma_daemons();
        let child = Command::new(tool)
            .args(["-t", &temperature.to_string(), "-g", &brightness_percent.to_string()])
            .envs(&environment)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        debug_log(&format!("  spawn result: {:?}", child.as_ref().map(|c| c.id())));
        wait_in_background(child);
    }
}

fn apply_with_night_daemon(tool: &str, brightness_percent: u32, temperature: u32) {
    // With a backlight, gamma only does the color / Con retroiluminación, el gamma solo pone el color
    let gamma = if has_backlight() { 100 } else { brightness_percent };
    if temperature >= NEUTRAL_TEMP_K && gamma >= 100 {
        stop_gamma_daemons();
        return;
    }
    if !NIGHT_DAEMON_UNAVAILABLE.load(Ordering::Relaxed) {
        if gamma_daemon::send_values(temperature, gamma) == Some(true) {
            return;
        }
        debug_log(&format!(
            "  no daemon yet: {tool} {} {temperature} {gamma}",
            gamma_daemon::FLAG
        ));
        stop_gamma_daemons();
        let stderr = open_debug_log().map_or_else(|_| Stdio::null(), Stdio::from);
        wait_in_background(
            Command::new(tool)
                .args([gamma_daemon::FLAG, &temperature.to_string(), &gamma.to_string()])
                .envs(session_environment())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(stderr)
                .spawn(),
        );
        // It only answers once it holds the gamma / Solo contesta cuando ya tiene el gamma
        let daemon_ready = (0..30).any(|_| {
            std::thread::sleep(Duration::from_millis(50));
            gamma_daemon::send_values(temperature, gamma) == Some(true)
        });
        if daemon_ready {
            return;
        }
        debug_log("  the daemon did not come up, falling back to wlsunset");
        NIGHT_DAEMON_UNAVAILABLE.store(true, Ordering::Relaxed);
    }
    match find_in_path("wlsunset") {
        Some(wlsunset) => apply_gamma_with(&wlsunset, brightness_percent, temperature),
        None => {
            debug_log("  no wlsunset to fall back to");
            GAMMA_FAILED.store(true, Ordering::Relaxed);
        }
    }
}

// One worker applies only the newest request / Un único hilo aplica solo la petición más reciente
pub fn queue_gamma(brightness_percent: u32, temperature: u32) {
    static QUEUE: OnceLock<mpsc::Sender<(u32, u32)>> = OnceLock::new();
    let sender = QUEUE.get_or_init(|| {
        let (sender, receiver) = mpsc::channel::<(u32, u32)>();
        std::thread::spawn(move || {
            while let Ok(mut request) = receiver.recv() {
                while let Ok(newer) = receiver.try_recv() {
                    request = newer;
                }
                apply_gamma(request.0, request.1);
            }
        });
        sender
    });
    let _ = sender.send((brightness_percent, temperature));
}

pub fn apply_night_mode(enabled: bool, temperature: u32, brightness_percent: u32) {
    let temperature = if enabled { temperature } else { NEUTRAL_TEMP_K };
    queue_gamma(brightness_percent, temperature);
}
