// Startup script: restores brightness and night light at every login.
// Script de arranque: restaura el brillo y la luz nocturna en cada inicio de sesión.

use crate::backend::common::system::file_name;
use crate::backend::features::brightness::gamma_daemon;
use crate::backend::features::brightness::has_backlight;
use crate::backend::features::brightness::night_light::{NEUTRAL_TEMP_K, gamma_tool};
use crate::config::Config;

// Shell lines that restore brightness and temperature at login / Líneas de shell que restauran brillo y temperatura al iniciar sesión
fn restore_commands(config: &Config, backlight: bool, tool: &str) -> String {
    let brightness = config.brightness;
    let temperature = if config.night_mode {
        config.night_temp
    } else {
        NEUTRAL_TEMP_K
    };
    let mut lines: Vec<String> = Vec::new();

    if backlight {
        lines.push(format!("    brightnessctl set {brightness}% &>/dev/null || true"));
    }

    if !tool.is_empty() {
        let brightness_factor = brightness as f64 / 100.0;
        lines.push(match (file_name(tool), backlight) {
            ("redshift" | "gammastep", true) => format!("    {tool} -P -O {temperature} &>/dev/null || true"),
            ("redshift" | "gammastep", false) => format!(
                "    {tool} -P -O {temperature} -b {brightness_factor:.2}:{brightness_factor:.2} &>/dev/null || true"
            ),
            ("hyprsunset", true) => hyprsunset_restore_script(tool, temperature, None),
            ("hyprsunset", false) => hyprsunset_restore_script(tool, temperature, Some(brightness)),
            ("hyprdesk", _) => night_daemon_restore_script(tool, temperature, if backlight { 100 } else { brightness }),
            ("wlsunset", _) if temperature >= NEUTRAL_TEMP_K => String::new(),
            ("wlsunset", _) => wlsunset_restore_script(tool, temperature),
            _ => String::new(),
        });
    }

    lines.retain(|line| !line.trim().is_empty());
    lines.join("\n")
}

// A second run only passes its values to the running daemon / Una segunda ejecución solo pasa sus valores al daemon que corre
fn night_daemon_restore_script(tool: &str, temperature: u32, gamma: u32) -> String {
    // If the binary moved, the one in PATH is used / Si el binario se movió, se usa el del PATH
    let find_binary = format!("    night=\"{tool}\"; [ -x \"$night\" ] || night=hyprdesk");
    let start_daemon = format!("\"$night\" {} {temperature} {gamma}", gamma_daemon::FLAG);
    if temperature >= NEUTRAL_TEMP_K && gamma >= 100 {
        String::new()
    } else if temperature >= NEUTRAL_TEMP_K {
        format!("{find_binary}\n    {start_daemon} &>/dev/null &")
    } else {
        // wlsunset only if the daemon could not start / wlsunset solo si el daemon no pudo arrancar
        let low = temperature.saturating_sub(1).max(1);
        format!(
            "{find_binary}\n    ( {start_daemon}; case $? in 1|2|126|127) command -v wlsunset >/dev/null && exec wlsunset -t {low} -T {temperature};; esac ) &>/dev/null &"
        )
    }
}

// The lock keeps two wlsunset from running at once / El bloqueo evita que corran dos wlsunset a la vez
fn wlsunset_restore_script(tool: &str, temperature: u32) -> String {
    let low = temperature.saturating_sub(1).max(1);
    [
        r#"    exec 9>"${XDG_RUNTIME_DIR:-/tmp}/hyprdesk-startup-${HYPRLAND_INSTANCE_SIGNATURE:-x}.lock""#.to_string(),
        "    flock 9 2>/dev/null || true".to_string(),
        r#"    own_wlsunset() { for p in $(pgrep -x -u "$(id -u)" wlsunset); do grep -qzx "HYPRLAND_INSTANCE_SIGNATURE=$HYPRLAND_INSTANCE_SIGNATURE" "/proc/$p/environ" 2>/dev/null && echo "$p"; done; }"#.to_string(),
        r#"    for p in $(own_wlsunset); do kill "$p"; done"#.to_string(),
        r#"    for _ in $(seq 40); do [ -z "$(own_wlsunset)" ] && break; sleep 0.05; done"#.to_string(),
        format!("    {tool} -t {low} -T {temperature} 9>&- &"),
    ]
    .join("\n")
}

fn hyprsunset_restore_script(tool: &str, temperature: u32, gamma: Option<u32>) -> String {
    let (gamma_flag, gamma_command) = match gamma {
        Some(gamma) => (
            format!(" -g {gamma}"),
            format!(" && hyprctl hyprsunset gamma {gamma} &>/dev/null"),
        ),
        None => (String::new(), String::new()),
    };
    [
        r#"    exec 9>"${XDG_RUNTIME_DIR:-/tmp}/hyprdesk-startup-${HYPRLAND_INSTANCE_SIGNATURE:-x}.lock""#.to_string(),
        "    flock 9 2>/dev/null || true".to_string(),
        r#"    sock="$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.hyprsunset.sock""#.to_string(),
        r#"    own_hyprsunset() { for p in $(pgrep -x -u "$(id -u)" hyprsunset); do grep -qzx "HYPRLAND_INSTANCE_SIGNATURE=$HYPRLAND_INSTANCE_SIGNATURE" "/proc/$p/environ" 2>/dev/null && echo "$p"; done; }"#.to_string(),
        format!(r#"    if [ -z "$(own_hyprsunset)" ] || ! {{ hyprctl hyprsunset temperature {temperature} &>/dev/null{gamma_command}; }}; then"#),
        r#"        for p in $(own_hyprsunset); do kill "$p"; done"#.to_string(),
        r#"        for _ in $(seq 40); do [ -z "$(own_hyprsunset)" ] && break; sleep 0.05; done"#.to_string(),
        r#"        rm -f "$sock""#.to_string(),
        format!("        {tool} -t {temperature}{gamma_flag} 9>&- &>/dev/null &"),
        r#"        for _ in $(seq 60); do [ -e "$sock" ] && break; sleep 0.05; done"#.to_string(),
        "    fi".to_string(),
    ]
    .join("\n")
}

// Writes the startup script and registers it once / Escribe el script de arranque y lo registra una vez
pub fn setup_autostart(config: &Config) {
    use crate::backend::common::hyprland;
    use crate::config::startup_script;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let restore = restore_commands(config, has_backlight(), &gamma_tool().unwrap_or_default());
    let script = format!("#!/bin/bash\n# HyprDesk startup — generado automáticamente.\n{restore}\n");
    let path = startup_script();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if fs::write(&path, &script).is_ok() {
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o755));
    }

    // Only touch Hyprland when the entry is new / Solo se toca Hyprland si la entrada es nueva
    let entry = path.display().to_string();
    if hyprland::load_state().autostart.as_deref() != Some(entry.as_str()) {
        let _ = hyprland::update(
            |state| state.autostart = Some(entry.clone()),
            |_, _| Vec::new(),
            hyprland::Reload::ConfigOnly,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::common::system::parse_environ;
    use std::process::{Command, Stdio};

    #[test]
    fn restore_covers_brightness_and_temperature() {
        let config = Config {
            brightness: 40,
            night_mode: true,
            night_temp: 3000,
            ..Config::default()
        };

        // Laptop: backlight for brightness, tool for temperature / Portátil: retroiluminación para el brillo, herramienta para la temperatura
        let laptop = restore_commands(&config, true, "/usr/bin/hyprsunset");
        assert!(laptop.contains("brightnessctl set 40%"), "falta el brillo: {laptop}");
        assert!(laptop.contains("-t 3000"), "falta la temperatura: {laptop}");
        assert!(
            !laptop.contains("hyprsunset gamma") && !laptop.contains(" -g "),
            "no debe bajar el brillo dos veces: {laptop}"
        );

        // Desktop: gamma does both / Sobremesa: el gamma hace las dos
        let desktop = restore_commands(&config, false, "/usr/bin/hyprsunset");
        assert!(
            !desktop.contains("brightnessctl"),
            "no hay retroiluminación que usar: {desktop}"
        );
        assert!(
            desktop.contains("/usr/bin/hyprsunset -t 3000 -g 40 ") && desktop.contains("gamma 40"),
            "{desktop}"
        );
        // Asks the running daemon before starting a new one / Pregunta al daemon que corre antes de arrancar otro
        assert!(
            desktop
                .find("flock 9")
                .is_some_and(|l| l < desktop.find("-t 3000 -g 40").unwrap()),
            "{desktop}"
        );
        assert!(
            desktop
                .find("hyprctl hyprsunset temperature 3000")
                .is_some_and(|i| i < desktop.find("-t 3000 -g 40").unwrap()),
            "{desktop}"
        );
        assert!(!desktop.contains("sleep 1 "), "{desktop}");

        let gammastep = restore_commands(&config, true, "/usr/bin/gammastep");
        assert!(
            gammastep.contains("brightnessctl set 40%") && gammastep.contains("-O 3000"),
            "{gammastep}"
        );
        assert!(
            !gammastep.contains(" -b "),
            "el brillo ya lo pone brightnessctl: {gammastep}"
        );
        // wlsunset needs -t below -T / wlsunset necesita -t por debajo de -T
        let wlsunset = restore_commands(&config, true, "/usr/bin/wlsunset");
        assert!(
            wlsunset.contains("-T 3000") && wlsunset.contains("-t 2999"),
            "{wlsunset}"
        );
        // The old daemon is stopped first / Primero se para el daemon anterior
        assert!(
            wlsunset
                .find("kill")
                .is_some_and(|k| k < wlsunset.find("-T 3000").unwrap()),
            "{wlsunset}"
        );

        // Night mode off restores neutral light / Con el modo noche apagado vuelve la luz neutra
        let day = Config {
            night_mode: false,
            ..config.clone()
        };
        assert!(restore_commands(&day, true, "/usr/bin/hyprsunset").contains("-t 6500"));
        assert!(!restore_commands(&day, true, "/usr/bin/wlsunset").contains("wlsunset"));

        // Our daemon / Nuestro daemon
        let own = restore_commands(&config, true, "/usr/bin/hyprdesk");
        assert!(
            own.contains("night=\"/usr/bin/hyprdesk\"; [ -x \"$night\" ] || night=hyprdesk"),
            "{own}"
        );
        assert!(
            own.contains("\"$night\" --night-daemon 3000 100; case $? in 1|2|126|127) "),
            "{own}"
        );
        assert!(restore_commands(&config, false, "/usr/bin/hyprdesk").contains("--night-daemon 3000 40; case $? in 1|2|126|127) command -v wlsunset >/dev/null && exec wlsunset -t 2999 -T 3000;; esac"));
        assert!(!restore_commands(&day, true, "/usr/bin/hyprdesk").contains("night-daemon"));
        assert!(restore_commands(&day, false, "/usr/bin/hyprdesk").contains("--night-daemon 6500 40 "));

        // No tool: brightness only / Sin herramienta: solo brillo
        assert!(restore_commands(&config, true, "").contains("brightnessctl"));
        assert_eq!(restore_commands(&config, false, ""), "");
    }

    fn fake_session(name: &str) -> (std::path::PathBuf, String) {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("hyprdesk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let signature = format!("hyprdesk-test-{name}-{}", std::process::id());
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::create_dir_all(dir.join("hypr").join(&signature)).unwrap();
        let fake_hyprsunset = "#!/bin/bash\nsock=\"$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.hyprsunset.sock\"\necho \"start $*\" >> \"$XDG_RUNTIME_DIR/log\"\ntrap 'rm -f \"$sock\"; exit 0' TERM\nsleep 0.2\n: > \"$sock\"\nfor _ in $(seq 100); do sleep 0.1; done\nrm -f \"$sock\"\n";
        let fake_hyprctl = "#!/bin/bash\n[ -e \"$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.hyprsunset.sock\" ] || exit 3\necho \"ctl $*\" >> \"$XDG_RUNTIME_DIR/log\"\n";
        for (file, body) in [("hyprsunset", fake_hyprsunset), ("hyprctl", fake_hyprctl)] {
            let path = dir.join("bin").join(file);
            std::fs::write(&path, body).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        (dir, signature)
    }

    fn run_startup(dir: &std::path::Path, signature: &str, script: &std::path::Path) -> std::process::Child {
        let path = format!(
            "{}:{}",
            dir.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        Command::new("bash")
            .arg(script)
            .env("PATH", path)
            .env("XDG_RUNTIME_DIR", dir)
            .env("HYPRLAND_INSTANCE_SIGNATURE", signature)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }

    fn stop_fake_daemons(signature: &str) {
        let Ok(processes) = std::fs::read_dir("/proc") else {
            return;
        };
        for entry in processes.flatten() {
            let environ = std::fs::read(entry.path().join("environ")).unwrap_or_default();
            let session = parse_environ(&environ).remove("HYPRLAND_INSTANCE_SIGNATURE");
            if session.as_deref() == Some(signature) {
                let _ = Command::new("kill").arg(entry.file_name()).output();
            }
        }
    }

    fn write_startup_script(script: &std::path::Path, config: &Config, tool: &std::path::Path) {
        let body = format!(
            "#!/bin/bash\n{}\n",
            restore_commands(config, false, &tool.display().to_string())
        );
        std::fs::write(script, body).unwrap();
    }

    #[test]
    fn two_startup_runs_leave_one_hyprsunset_with_the_saved_brightness() {
        let (dir, signature) = fake_session("twice");
        let config = Config {
            brightness: 40,
            night_mode: true,
            night_temp: 3000,
            ..Config::default()
        };
        let tool = dir.join("bin/hyprsunset");
        let script = dir.join("startup.sh");
        write_startup_script(&script, &config, &tool);

        let (mut first_run, mut second_run) = (
            run_startup(&dir, &signature, &script),
            run_startup(&dir, &signature, &script),
        );
        let both_succeeded = first_run.wait().unwrap().success() & second_run.wait().unwrap().success();
        let log = std::fs::read_to_string(dir.join("log")).unwrap_or_default();
        let socket_exists = dir.join("hypr").join(&signature).join(".hyprsunset.sock").exists();
        let later = Config {
            brightness: 55,
            ..config.clone()
        };
        write_startup_script(&script, &later, &tool);
        let third_succeeded = run_startup(&dir, &signature, &script).wait().unwrap().success();
        let final_log = std::fs::read_to_string(dir.join("log")).unwrap_or_default();

        stop_fake_daemons(&signature);
        let _ = std::fs::remove_dir_all(&dir);

        assert!(both_succeeded && third_succeeded, "{final_log}");
        assert_eq!(
            log.lines().filter(|l| l.starts_with("start ")).collect::<Vec<_>>(),
            ["start -t 3000 -g 40"],
            "{log}"
        );
        assert!(socket_exists, "el daemon que queda conserva su socket: {log}");
        assert!(
            log.contains("ctl hyprsunset gamma 40"),
            "la segunda ejecución solo pasa los valores: {log}"
        );
        assert_eq!(
            final_log.lines().filter(|l| l.starts_with("start ")).count(),
            1,
            "{final_log}"
        );
        assert!(
            final_log.ends_with("ctl hyprsunset temperature 3000\nctl hyprsunset gamma 55\n"),
            "{final_log}"
        );
    }

    // A daemon without its socket is replaced / Un daemon sin su socket se sustituye
    #[test]
    fn a_hyprsunset_that_lost_its_socket_is_replaced() {
        let (dir, signature) = fake_session("deaf");
        let config = Config {
            brightness: 40,
            night_mode: true,
            night_temp: 3000,
            ..Config::default()
        };
        let tool = dir.join("bin/hyprsunset");
        let script = dir.join("startup.sh");
        write_startup_script(&script, &config, &tool);
        let socket = dir.join("hypr").join(&signature).join(".hyprsunset.sock");

        let first_succeeded = run_startup(&dir, &signature, &script).wait().unwrap().success();
        std::fs::remove_file(&socket).unwrap();
        let second_succeeded = run_startup(&dir, &signature, &script).wait().unwrap().success();
        let log = std::fs::read_to_string(dir.join("log")).unwrap_or_default();
        let socket_exists = socket.exists();

        stop_fake_daemons(&signature);
        let _ = std::fs::remove_dir_all(&dir);

        assert!(first_succeeded && second_succeeded, "{log}");
        assert_eq!(
            log.lines().filter(|l| l.starts_with("start -t 3000 -g 40")).count(),
            2,
            "{log}"
        );
        assert!(socket_exists, "{log}");
    }
}
