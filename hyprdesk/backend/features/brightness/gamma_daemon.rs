// Night daemon: holds the screen gamma and takes new values over a socket.
// Daemon de noche: mantiene el gamma de la pantalla y recibe valores por un socket.

use std::fs;
use std::io::{self, BufRead, BufReader, Seek, Write};
use std::os::fd::AsFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use wayland_client::protocol::{wl_output::WlOutput, wl_registry};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::gamma_control::v1::client::zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1;
use wayland_protocols_wlr::gamma_control::v1::client::zwlr_gamma_control_v1::{self, ZwlrGammaControlV1};

pub const FLAG: &str = "--night-daemon";

use super::night_light::NEUTRAL_TEMP_K;

fn runtime_dir() -> PathBuf {
    std::env::var("XDG_RUNTIME_DIR").map_or_else(|_| PathBuf::from("/tmp"), PathBuf::from)
}

// One socket and pid file per session / Un socket y un fichero de pid por sesión
fn session_file(ext: &str) -> PathBuf {
    let session = std::env::var("HYPRLAND_INSTANCE_SIGNATURE")
        .or_else(|_| std::env::var("WAYLAND_DISPLAY"))
        .unwrap_or_else(|_| "x".into());
    runtime_dir().join(format!("hyprdesk-night-{session}.{ext}"))
}

fn socket_path() -> PathBuf {
    session_file("sock")
}

fn pid_path() -> PathBuf {
    session_file("pid")
}

fn remove_session_files() {
    let _ = fs::remove_file(socket_path());
    let _ = fs::remove_file(pid_path());
}

fn send_command(line: &str) -> Option<String> {
    let mut stream = UnixStream::connect(socket_path()).ok()?;
    // Over a second means it is hung / Más de un segundo es que está colgado
    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
    writeln!(stream, "{line}").ok()?;
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply).ok()?;
    (!reply.trim().is_empty()).then(|| reply.trim().to_string())
}

// None: no daemon. false: it holds no output / None: no hay daemon. false: no tiene ninguna salida
pub fn send_values(temperature: u32, brightness_percent: u32) -> Option<bool> {
    send_command(&format!("set {temperature} {brightness_percent}")).map(|reply| reply == "ok")
}

// Rules out zombies and recycled pids / Descarta zombis y pids reciclados
fn is_night_daemon(pid: u32) -> bool {
    pid != std::process::id()
        && fs::read(format!("/proc/{pid}/cmdline"))
            .is_ok_and(|c| c.split(|b| *b == 0).any(|arg| arg == FLAG.as_bytes()))
}

fn recorded_daemon_pid() -> Option<u32> {
    let pid = fs::read_to_string(pid_path()).ok()?.trim().parse().ok()?;
    is_night_daemon(pid).then_some(pid)
}

// Stops the daemon and waits for the gamma to be free / Para el daemon y espera a que el gamma quede libre
pub fn stop() {
    let recorded = recorded_daemon_pid();
    let answered = send_command("quit").is_some();
    if let Some(pid) = recorded {
        let signal = |name: &str| {
            let _ = Command::new("kill").args([name, &pid.to_string()]).output();
        };
        for round in 0..80 {
            if !is_night_daemon(pid) {
                break;
            }
            // No answer: kill it now / Sin respuesta: se mata ya
            if (round == 0 && !answered) || round == 40 {
                signal("-KILL");
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    remove_session_files();
    if answered || recorded.is_some() {
        std::thread::sleep(Duration::from_millis(100));
    }
}

// RGB factors for a temperature, relative to 6500K / Factores RGB de una temperatura, respecto a 6500K
fn white_point(temperature: u32) -> (f64, f64, f64) {
    let green = |t: f64| 99.470_802_586_1 * t.ln() - 161.119_568_166_1;
    let blue = |t: f64| {
        if t <= 19.0 {
            0.0
        } else {
            138.517_731_223_1 * (t - 10.0).ln() - 305.044_792_730_7
        }
    };
    let t = f64::from(temperature.clamp(1000, NEUTRAL_TEMP_K)) / 100.0;
    let neutral = f64::from(NEUTRAL_TEMP_K) / 100.0;
    (
        1.0,
        (green(t) / green(neutral)).clamp(0.0, 1.0),
        (blue(t) / blue(neutral)).clamp(0.0, 1.0),
    )
}

// Red, green and blue ramps, one after another / Rampas de rojo, verde y azul, una tras otra
fn gamma_ramps(size: usize, temperature: u32, brightness_percent: u32) -> Vec<u16> {
    let (r, g, b) = white_point(temperature);
    let level = f64::from(brightness_percent.clamp(10, 100)) / 100.0;
    let last = size.saturating_sub(1).max(1) as f64;
    [r, g, b]
        .iter()
        .flat_map(|channel| (0..size).map(move |i| (i as f64 / last * channel * level * 65535.0).round() as u16))
        .collect()
}

// Only the descriptor is needed, so the file is deleted / Solo hace falta el descriptor, así que el fichero se borra
fn write_ramp_file(table: &[u16]) -> io::Result<fs::File> {
    let path = runtime_dir().join(format!("hyprdesk-night-ramp-{}", std::process::id()));
    let _ = fs::remove_file(&path);
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)?;
    let _ = fs::remove_file(&path);
    let bytes: Vec<u8> = table.iter().flat_map(|v| v.to_ne_bytes()).collect();
    file.write_all(&bytes)?;
    file.rewind()?;
    Ok(file)
}

struct OutputGamma {
    // Wayland global id / Id global de Wayland
    name: u32,
    output: WlOutput,
    control: Option<ZwlrGammaControlV1>,
    size: usize,
    refusals: u8,
}

// Outputs without gamma (virtual ones) always refuse / Las salidas sin gamma (virtuales) siempre se niegan
const MAX_REFUSALS: u8 = 3;

struct GammaState {
    temperature: u32,
    brightness_percent: u32,
    manager: Option<ZwlrGammaControlManagerV1>,
    outputs: Vec<OutputGamma>,
}

// Keeps working after a panic in another thread / Sigue funcionando tras un pánico en otro hilo
fn lock(shared: &Mutex<GammaState>) -> MutexGuard<'_, GammaState> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

impl GammaState {
    fn holds_any_output(&self) -> bool {
        self.outputs.iter().any(|o| o.control.is_some() && o.size > 0)
    }

    fn request_gamma_controls(&mut self, queue_handle: &QueueHandle<WaylandHandler>) {
        let Some(manager) = &self.manager else { return };
        let waiting = |output: &&mut OutputGamma| output.control.is_none() && output.refusals < MAX_REFUSALS;
        for output_gamma in self.outputs.iter_mut().filter(waiting) {
            output_gamma.control =
                Some(manager.get_gamma_control(&output_gamma.output, queue_handle, output_gamma.name));
        }
    }

    fn apply_to_output(&self, output_gamma: &OutputGamma) {
        let Some(control) = &output_gamma.control else {
            return;
        };
        if output_gamma.size == 0 {
            return;
        }
        match write_ramp_file(&gamma_ramps(
            output_gamma.size,
            self.temperature,
            self.brightness_percent,
        )) {
            Ok(file) => control.set_gamma(file.as_fd()),
            Err(e) => eprintln!(
                "hyprdesk night daemon: ramp for output {} failed: {e}",
                output_gamma.name
            ),
        }
    }

    fn apply_to_all(&self) {
        for output_gamma in &self.outputs {
            self.apply_to_output(output_gamma);
        }
    }

    fn release_all(&mut self) {
        for output_gamma in self.outputs.drain(..) {
            if let Some(control) = output_gamma.control {
                control.destroy();
            }
        }
    }
}

struct WaylandHandler {
    shared: Arc<Mutex<GammaState>>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for WaylandHandler {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        queue_handle: &QueueHandle<Self>,
    ) {
        let mut shared = lock(&state.shared);
        match event {
            wl_registry::Event::Global { name, interface, .. } => match interface.as_str() {
                "wl_output" => {
                    let output = registry.bind::<WlOutput, _, _>(name, 1, queue_handle, ());
                    shared.outputs.push(OutputGamma {
                        name,
                        output,
                        control: None,
                        size: 0,
                        refusals: 0,
                    });
                    shared.request_gamma_controls(queue_handle);
                }
                "zwlr_gamma_control_manager_v1" => {
                    shared.manager = Some(registry.bind::<ZwlrGammaControlManagerV1, _, _>(name, 1, queue_handle, ()));
                    shared.request_gamma_controls(queue_handle);
                }
                _ => {}
            },
            wl_registry::Event::GlobalRemove { name } => {
                let Some(index) = shared.outputs.iter().position(|output| output.name == name) else {
                    return;
                };
                if let Some(control) = shared.outputs.remove(index).control {
                    control.destroy();
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<ZwlrGammaControlV1, u32> for WaylandHandler {
    fn event(
        state: &mut Self,
        control: &ZwlrGammaControlV1,
        event: zwlr_gamma_control_v1::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let mut shared = lock(&state.shared);
        let Some(i) = shared.outputs.iter().position(|o| o.name == *name) else {
            return;
        };
        match event {
            zwlr_gamma_control_v1::Event::GammaSize { size } => {
                shared.outputs[i].size = size as usize;
                shared.apply_to_output(&shared.outputs[i]);
            }
            // Taken or gone: asked again on the next change / Ocupado o desaparecido: se vuelve a pedir en el próximo cambio
            zwlr_gamma_control_v1::Event::Failed => {
                eprintln!("hyprdesk night daemon: gamma control of output {name} failed");
                control.destroy();
                shared.outputs[i].control = None;
                shared.outputs[i].size = 0;
                shared.outputs[i].refusals += 1;
            }
            _ => {}
        }
    }
}

impl Dispatch<WlOutput, ()> for WaylandHandler {
    fn event(
        _: &mut Self,
        _: &WlOutput,
        _: <WlOutput as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrGammaControlManagerV1, ()> for WaylandHandler {
    fn event(
        _: &mut Self,
        _: &ZwlrGammaControlManagerV1,
        _: <ZwlrGammaControlManagerV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

// Never two daemons: a second one passes its values and exits / Nunca dos daemons: el segundo pasa sus valores y sale
fn bind_socket(temperature: u32, brightness_percent: u32) -> io::Result<Option<UnixListener>> {
    let mut last = io::Error::other("no attempt");
    for _ in 0..3 {
        if send_values(temperature, brightness_percent).is_some() {
            return Ok(None);
        }
        match UnixListener::bind(socket_path()) {
            Ok(listener) => return Ok(Some(listener)),
            Err(e) => last = e,
        }
        // Another start won, or the socket is stale / Otro arranque ganó, o el socket es un resto
        if send_values(temperature, brightness_percent).is_some() {
            return Ok(None);
        }
        stop();
    }
    Err(last)
}

fn serve_requests(
    listener: UnixListener,
    shared: Arc<Mutex<GammaState>>,
    connection: Connection,
    queue_handle: QueueHandle<WaylandHandler>,
) {
    for stream in listener.incoming().flatten() {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
        let mut line = String::new();
        if BufReader::new(&stream).read_line(&mut line).is_err() {
            continue;
        }
        let mut words = line.split_whitespace();
        match words.next() {
            Some("set") => {
                let (Some(temperature), Some(brightness_percent)) = (
                    words.next().and_then(|w| w.parse().ok()),
                    words.next().and_then(|w| w.parse().ok()),
                ) else {
                    continue;
                };
                let applied = {
                    let mut shared = lock(&shared);
                    shared.temperature = temperature;
                    shared.brightness_percent = brightness_percent;
                    shared.request_gamma_controls(&queue_handle);
                    shared.apply_to_all();
                    shared.outputs.is_empty() || shared.holds_any_output()
                };
                let _ = connection.flush();
                let _ = writeln!(&stream, "{}", if applied { "ok" } else { "failed" });
            }
            Some("quit") => {
                lock(&shared).release_all();
                let _ = connection.flush();
                remove_session_files();
                let _ = writeln!(&stream, "ok");
                std::process::exit(0);
            }
            _ => {}
        }
    }
}

// Runs until the session ends or it gets "quit" / Corre hasta que acaba la sesión o recibe "quit"
pub fn run(args: &[String]) -> i32 {
    let value = |i: usize, default: u32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(default);
    let (temperature, brightness_percent) = (value(0, NEUTRAL_TEMP_K), value(1, 100));

    let listener = match bind_socket(temperature, brightness_percent) {
        Ok(Some(listener)) => listener,
        Ok(None) => return 0,
        Err(e) => {
            eprintln!("hyprdesk night daemon: socket {}: {e}", socket_path().display());
            return 1;
        }
    };
    let _ = fs::write(pid_path(), std::process::id().to_string());
    let fail = |msg: String| {
        eprintln!("hyprdesk night daemon: {msg}");
        remove_session_files();
        1
    };

    let connection = match Connection::connect_to_env() {
        Ok(connection) => connection,
        Err(e) => return fail(format!("no Wayland display: {e}")),
    };
    let shared = Arc::new(Mutex::new(GammaState {
        temperature,
        brightness_percent,
        manager: None,
        outputs: Vec::new(),
    }));
    let mut state = WaylandHandler { shared: shared.clone() };
    let mut queue = connection.new_event_queue();
    connection.display().get_registry(&queue.handle(), ());
    if let Err(e) = queue.roundtrip(&mut state) {
        return fail(format!("registry: {e}"));
    }
    if lock(&shared).manager.is_none() {
        return fail("the compositor has no gamma control".into());
    }
    if let Err(e) = queue.roundtrip(&mut state) {
        return fail(format!("outputs: {e}"));
    }
    let refused = {
        let shared = lock(&shared);
        !shared.outputs.is_empty() && !shared.holds_any_output()
    };
    if refused {
        return fail("no output gave its gamma, another program holds it".into());
    }

    let (socket_state, socket_connection, queue_handle) = (shared.clone(), connection.clone(), queue.handle());
    std::thread::spawn(move || serve_requests(listener, socket_state, socket_connection, queue_handle));

    while queue.blocking_dispatch(&mut state).is_ok() {}
    remove_session_files();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_light_leaves_the_screen_untouched() {
        assert_eq!(white_point(6500), (1.0, 1.0, 1.0));
        assert_eq!(gamma_ramps(256, 6500, 100).last(), Some(&65535));
        assert!(gamma_ramps(256, 6500, 100).iter().step_by(256).all(|v| *v == 0));
    }

    #[test]
    fn warmer_light_takes_blue_first() {
        let (r, g, b) = white_point(3000);
        assert!(r > g && g > b && b > 0.0, "{r} {g} {b}");
        let (_, warmer_g, warmer_b) = white_point(2000);
        assert!(warmer_g < g && warmer_b < b);
    }

    #[test]
    fn ramps_rise_and_follow_the_brightness() {
        let table = gamma_ramps(1024, 4000, 50);
        assert_eq!(table.len(), 3 * 1024);
        for channel in table.chunks(1024) {
            assert!(channel.windows(2).all(|w| w[0] <= w[1]));
        }
        // Red is full, so it tops out at the brightness / El rojo es completo, así que llega hasta el brillo
        assert_eq!(table[1023], 32768);
    }
}
