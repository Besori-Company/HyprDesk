// System helpers: commands, processes and the current session.
// Utilidades del sistema: comandos, procesos y la sesión actual.

use std::collections::HashMap;
use std::process::Command;
use std::time::Duration;

pub type Environment = HashMap<String, String>;

// Runs a command and returns its exit code and trimmed stdout / Ejecuta un comando y devuelve su código y su salida
pub fn run_command(command: &[&str]) -> (i32, String) {
    match Command::new(command[0]).args(&command[1..]).output() {
        Ok(output) => (
            output.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&output.stdout).trim().to_string(),
        ),
        Err(_) => (-1, String::new()),
    }
}

pub fn find_in_path(program: &str) -> Option<String> {
    let (exit_code, path) = run_command(&["which", program]);
    if exit_code == 0 && !path.is_empty() {
        Some(path)
    } else {
        None
    }
}

pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn is_wayland() -> bool {
    std::env::var("WAYLAND_DISPLAY").is_ok() || std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
}

pub fn is_hyprland() -> bool {
    std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok()
        || std::env::var("XDG_CURRENT_DESKTOP")
            .as_deref()
            .map(|s| s.to_lowercase())
            == Ok("hyprland".into())
        || std::env::var("XDG_SESSION_DESKTOP")
            .as_deref()
            .map(|s| s.to_lowercase())
            == Ok("hyprland".into())
}

pub fn open_debug_log() -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("/tmp/hyprdesk_debug.log")
}

pub fn debug_log(message: &str) {
    use std::io::Write;
    if let Ok(mut file) = open_debug_log() {
        let _ = writeln!(file, "{message}");
    }
}

pub fn read_trimmed(path: impl AsRef<std::path::Path>) -> String {
    std::fs::read_to_string(path)
        .map(|text| text.trim().to_string())
        .unwrap_or_default()
}

// Waits for the child in the background so it leaves no zombie / Espera al hijo en segundo plano para que no quede zombi
pub fn wait_in_background(child: std::io::Result<std::process::Child>) {
    if let Ok(mut child) = child {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
}

// A zombie still has /proc but is already gone / Un zombi sigue en /proc pero ya no está vivo
fn is_process_alive(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .is_ok_and(|stat| stat.rsplit_once(") ").is_some_and(|(_, state)| !state.starts_with('Z')))
}

// Hyprland locks the gamma if two clients hold it at once / Hyprland bloquea el gamma si dos clientes lo tienen a la vez
pub fn wait_until_exited(pids: &[u32]) {
    if pids.is_empty() {
        return;
    }
    for round in 0..60 {
        if !pids.iter().any(|pid| is_process_alive(*pid)) {
            break;
        }
        if round == 30 {
            for pid in pids {
                let _ = Command::new("kill").args(["-KILL", &pid.to_string()]).output();
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // The compositor frees the gamma shortly after / El compositor libera el gamma poco después
    std::thread::sleep(Duration::from_millis(100));
}

// /proc/<pid>/environ is a list of KEY=value separated by NUL / /proc/<pid>/environ es una lista de CLAVE=valor separada por NUL
pub fn parse_environ(raw: &[u8]) -> Environment {
    raw.split(|byte| *byte == 0)
        .filter_map(|entry| std::str::from_utf8(entry).ok()?.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

// Same Hyprland instance, or else same display / Misma instancia de Hyprland, o si no el mismo display
pub fn same_session(own: &Environment, other: &Environment) -> bool {
    let value_of = |env: &Environment, key: &str| env.get(key).cloned().unwrap_or_default();
    let own_signature = value_of(own, "HYPRLAND_INSTANCE_SIGNATURE");
    let other_signature = value_of(other, "HYPRLAND_INSTANCE_SIGNATURE");
    if !own_signature.is_empty() && !other_signature.is_empty() {
        return own_signature == other_signature;
    }
    if !value_of(own, "WAYLAND_DISPLAY").is_empty() {
        return value_of(own, "WAYLAND_DISPLAY") == value_of(other, "WAYLAND_DISPLAY")
            && value_of(own, "XDG_RUNTIME_DIR") == value_of(other, "XDG_RUNTIME_DIR");
    }
    value_of(own, "DISPLAY") == value_of(other, "DISPLAY")
}

pub fn session_environment() -> Environment {
    let mut environment = HashMap::new();
    for name in [
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "DISPLAY",
        "HYPRLAND_INSTANCE_SIGNATURE",
        "XDG_CURRENT_DESKTOP",
    ] {
        if let Ok(value) = std::env::var(name) {
            environment.insert(name.to_string(), value);
        }
    }
    environment
}

#[cfg(test)]
mod tests {
    use super::*;

    fn environment(vars: &[(&str, &str)]) -> Environment {
        vars.iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    // A nested Hyprland never stops the real session's light / Un Hyprland anidado nunca para la luz de la sesión real
    #[test]
    fn gamma_daemons_of_another_session_are_spared() {
        let nested = environment(&[
            ("HYPRLAND_INSTANCE_SIGNATURE", "nested"),
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("XDG_RUNTIME_DIR", "/run/user/1000/hdt"),
        ]);
        let real = environment(&[
            ("HYPRLAND_INSTANCE_SIGNATURE", "real"),
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ]);
        assert!(!same_session(&nested, &real));
        assert!(same_session(&real, &real.clone()));

        // Without the signature, display and runtime dir decide / Sin la firma, deciden el display y el runtime dir
        let service = environment(&[("WAYLAND_DISPLAY", "wayland-1"), ("XDG_RUNTIME_DIR", "/run/user/1000")]);
        assert!(same_session(&real, &service));
        assert!(!same_session(&nested, &service));

        // X11 tools only have DISPLAY / Las herramientas de X11 solo tienen DISPLAY
        assert!(same_session(
            &environment(&[("DISPLAY", ":0")]),
            &environment(&[("DISPLAY", ":0")])
        ));
        assert!(!same_session(
            &environment(&[("DISPLAY", ":0")]),
            &environment(&[("DISPLAY", ":1")])
        ));
    }

    #[test]
    fn proc_environ_is_split_on_nul() {
        let parsed = parse_environ(b"HYPRLAND_INSTANCE_SIGNATURE=abc\0XDG_RUNTIME_DIR=/run/user/1000\0BROKEN\0");
        assert_eq!(
            parsed.get("HYPRLAND_INSTANCE_SIGNATURE").map(String::as_str),
            Some("abc")
        );
        assert_eq!(parsed.len(), 2);
    }
}
