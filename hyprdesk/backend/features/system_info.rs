// What this computer has and runs / Lo que tiene y ejecuta este equipo

use crate::backend::common::hyprland::{Provider, detect_provider};
use crate::backend::common::system::{read_trimmed as read, run_command};
use crate::backend::features::monitors;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub struct Gpu {
    pub name: String,
    pub vram: Option<u64>,
    pub driver: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Disk {
    pub model: String,
    pub size: u64,
    pub ssd: bool,
}

#[derive(Clone, Default)]
pub struct Logo {
    pub size: u32,
    pub rgba: Vec<u8>,
    // Opaque corners get rounded / Las esquinas opacas se redondean
    pub square: bool,
}

impl std::fmt::Debug for Logo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Logo({}px, square {})", self.size, self.square)
    }
}

#[derive(Clone, Debug, Default)]
pub struct SystemInfo {
    pub distro_name: String,
    pub distro_version: String,
    pub logo: Option<Logo>,
    pub hostname: String,
    pub model: Option<String>,
    pub cpu: String,
    pub cores: usize,
    pub threads: usize,
    pub max_ghz: Option<f64>,
    pub gpus: Vec<Gpu>,
    pub memory_total: u64,
    pub memory_used: u64,
    pub disk: Option<Disk>,
    pub disk_total: u64,
    pub disk_used: u64,
    // Percent and charging / Porcentaje y si carga
    pub battery: Option<(u32, bool)>,
    pub kernel: String,
    pub hyprland: Option<String>,
    pub lua: bool,
    pub uptime_seconds: u64,
    pub monitors: Vec<String>,
}

pub fn collect() -> SystemInfo {
    let (memory_total, memory_used) = parse_meminfo(&read("/proc/meminfo"));
    let (disk_total, disk_used) = parse_df(&run_command(&["df", "-B1", "--output=size,used", "/"]).1);
    let cpuinfo = read("/proc/cpuinfo");
    let os_release = read("/etc/os-release");
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    SystemInfo {
        distro_name: os_field(&os_release, "NAME=").unwrap_or_else(|| "Linux".into()),
        distro_version: os_field(&os_release, "VERSION=")
            .or_else(|| os_field(&os_release, "VERSION_ID="))
            .unwrap_or_default(),
        logo: find_logo(&logo_names(&os_release)).and_then(|path| draw_logo(&path)),
        hostname: read("/proc/sys/kernel/hostname"),
        model: machine_model(),
        cpu: cpu_model(&cpuinfo),
        cores: physical_cores(&cpuinfo).unwrap_or(threads),
        threads,
        max_ghz: read("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
            .parse::<f64>()
            .ok()
            .map(|khz| khz / 1_000_000.0),
        gpus: gpus(),
        memory_total,
        memory_used,
        disk: boot_disk(),
        disk_total,
        disk_used,
        battery: battery(),
        kernel: read("/proc/sys/kernel/osrelease"),
        hyprland: hyprland_version(),
        lua: detect_provider() == Provider::Lua,
        uptime_seconds: read("/proc/uptime")
            .split_whitespace()
            .next()
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or(0.0) as u64,
        monitors: monitors::connected_monitors()
            .iter()
            .map(|monitor| format!("{} {}×{}", monitor.name, monitor.width, monitor.height))
            .collect(),
    }
}

fn battery() -> Option<(u32, bool)> {
    fs::read_dir("/sys/class/power_supply")
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        // Mice and headsets report a Device scope / Ratones y cascos indican scope Device
        .filter(|path| read(path.join("type")) == "Battery" && read(path.join("scope")) != "Device")
        .find_map(|path| {
            let percent: u32 = read(path.join("capacity")).parse().ok()?;
            Some((percent.min(100), read(path.join("status")) == "Charging"))
        })
}

fn os_field(text: &str, key: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.strip_prefix(key))
        .map(|value| value.trim_matches('"').to_string())
        .filter(|value| !value.is_empty())
}

fn logo_names(os_release: &str) -> Vec<String> {
    let mut names: Vec<String> = os_field(os_release, "LOGO=").into_iter().collect();
    if let Some(id) = os_field(os_release, "ID=") {
        for name in [
            format!("{id}-logo-icon"),
            format!("{id}-logo"),
            format!("distributor-logo-{id}"),
            id,
        ] {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

const LOGO_PIXELS: u32 = 192;

fn draw_logo(path: &Path) -> Option<Logo> {
    use resvg::tiny_skia::{Pixmap, Transform};
    let size = LOGO_PIXELS;
    let mut canvas = Pixmap::new(size, size)?;
    if path.extension().is_some_and(|ext| ext == "svg") {
        let tree = resvg::usvg::Tree::from_data(&fs::read(path).ok()?, &resvg::usvg::Options::default()).ok()?;
        let (width, height) = (tree.size().width(), tree.size().height());
        let scale = size as f32 / width.max(height);
        let (dx, dy) = (
            (size as f32 - width * scale) / 2.0,
            (size as f32 - height * scale) / 2.0,
        );
        resvg::render(
            &tree,
            Transform::from_row(scale, 0.0, 0.0, scale, dx, dy),
            &mut canvas.as_mut(),
        );
    } else {
        let picture = image::open(path).ok()?.to_rgba8();
        let picture = image::imageops::resize(
            &picture,
            size.min(picture.width() * size / picture.width().max(picture.height())),
            size.min(picture.height() * size / picture.width().max(picture.height())),
            image::imageops::FilterType::Lanczos3,
        );
        let mut layer = Pixmap::new(picture.width(), picture.height())?;
        for (pixel, source) in layer.pixels_mut().iter_mut().zip(picture.pixels()) {
            let [r, g, b, a] = source.0;
            *pixel = resvg::tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
        let (dx, dy) = ((size - picture.width()) / 2, (size - picture.height()) / 2);
        canvas.draw_pixmap(
            dx as i32,
            dy as i32,
            layer.as_ref(),
            &resvg::tiny_skia::PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    let rgba: Vec<u8> = canvas
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    let square = is_square(&rgba, size);
    Some(Logo { size, rgba, square })
}

fn is_square(rgba: &[u8], size: u32) -> bool {
    let inset = 2;
    let far = size - 1 - inset;
    [(inset, inset), (far, inset), (inset, far), (far, far)]
        .iter()
        .all(|&(x, y)| rgba[((y * size + x) * 4 + 3) as usize] > 200)
}

// The hicolor theme goes first / El tema hicolor va primero
fn find_logo(names: &[String]) -> Option<PathBuf> {
    let root = Path::new("/usr/share/icons");
    let mut themes: Vec<PathBuf> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && !path.ends_with("hicolor"))
        .collect();
    themes.sort();
    themes.insert(0, root.join("hicolor"));
    let sizes = ["256x256", "192x192", "128x128", "96x96", "64x64", "48x48"];
    for name in names {
        for theme in &themes {
            let mut candidates = vec![
                theme.join(format!("scalable/apps/{name}.svg")),
                theme.join(format!("apps/scalable/{name}.svg")),
                theme.join(format!("apps/64/{name}.svg")),
                theme.join(format!("apps/48/{name}.svg")),
            ];
            for size in sizes {
                candidates.push(theme.join(format!("{size}/apps/{name}.svg")));
                candidates.push(theme.join(format!("{size}/apps/{name}.png")));
            }
            if let Some(found) = candidates.into_iter().find(|path| path.is_file()) {
                return Some(found);
            }
        }
        for extension in ["svg", "png"] {
            let pixmap = PathBuf::from(format!("/usr/share/pixmaps/{name}.{extension}"));
            if pixmap.is_file() {
                return Some(pixmap);
            }
        }
    }
    None
}

fn cpuinfo_field<'a>(cpuinfo: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> {
    cpuinfo.lines().filter_map(move |line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == key).then(|| value.trim())
    })
}

fn cpu_model(cpuinfo: &str) -> String {
    cpuinfo_field(cpuinfo, "model name")
        .next()
        .unwrap_or_default()
        .to_string()
}

// One entry per socket / Una entrada por zócalo
fn physical_cores(cpuinfo: &str) -> Option<usize> {
    let per_socket: usize = cpuinfo_field(cpuinfo, "cpu cores").next()?.parse().ok()?;
    let mut sockets: Vec<&str> = cpuinfo_field(cpuinfo, "physical id").collect();
    sockets.sort();
    sockets.dedup();
    Some(per_socket * sockets.len().max(1))
}

// Some firmware leaves filler names / Algunos firmware dejan nombres de relleno
fn is_filler(text: &str) -> bool {
    let lower = text.to_lowercase();
    text.is_empty()
        || [
            "to be filled",
            "system product name",
            "default string",
            "not applicable",
            "o.e.m.",
        ]
        .iter()
        .any(|filler| lower.contains(filler))
}

fn machine_model() -> Option<String> {
    let vendor = read("/sys/class/dmi/id/sys_vendor");
    let product = read("/sys/class/dmi/id/product_name");
    let board = read("/sys/class/dmi/id/board_name");
    let name = if is_filler(&product) { board } else { product };
    if is_filler(&name) {
        return None;
    }
    let vendor = vendor
        .replace(" Technology Co., Ltd.", "")
        .replace(" Co., Ltd.", "")
        .replace(" Inc.", "")
        .replace(" Corporation", "");
    Some(if is_filler(&vendor) {
        name
    } else {
        format!("{vendor} {name}")
    })
}

// Total and used memory in bytes / Memoria total y usada en bytes
fn parse_meminfo(text: &str) -> (u64, u64) {
    let field = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|kib| kib.parse::<u64>().ok())
            .unwrap_or(0)
            * 1024
    };
    let total = field("MemTotal:");
    (total, total.saturating_sub(field("MemAvailable:")))
}

fn parse_df(text: &str) -> (u64, u64) {
    let numbers: Vec<u64> = text
        .lines()
        .last()
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|value| value.parse().ok())
        .collect();
    match numbers[..] {
        [total, used] => (total, used),
        _ => (0, 0),
    }
}

// ── Graphics / Gráficos ──────────────────────────────────────

fn short_vendor(vendor: &str) -> &str {
    let lower = vendor.to_lowercase();
    if lower.contains("nvidia") {
        "NVIDIA"
    } else if lower.contains("intel") {
        "Intel"
    } else if lower.contains("amd") || lower.starts_with("ati ") {
        "AMD"
    } else {
        vendor
    }
}

// PCI address and name / Dirección PCI y nombre
fn parse_lspci(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let slot = line.split_whitespace().next()?.to_string();
            let fields: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
            let (class, vendor, device) = (fields.first()?, fields.get(1)?, fields.get(2)?);
            if !["VGA", "3D", "Display"].iter().any(|kind| class.contains(kind)) {
                return None;
            }
            // The marketing name sits in brackets / El nombre comercial va entre corchetes
            let device = device
                .rsplit_once('[')
                .and_then(|(_, name)| name.strip_suffix(']'))
                .unwrap_or(device);
            Some((slot, format!("{} {device}", short_vendor(vendor))))
        })
        .collect()
}

// Memory and driver version / Memoria y versión del driver
fn parse_nvidia_smi(text: &str) -> Option<(u64, String)> {
    let line = text.lines().next()?;
    let mut fields = line.split(',').map(str::trim);
    let mib: u64 = fields.next()?.parse().ok()?;
    Some((mib * 1024 * 1024, fields.next()?.to_string()))
}

fn gpus() -> Vec<Gpu> {
    let found = parse_lspci(&run_command(&["lspci", "-mm", "-D"]).1);
    let mut nvidia: Option<Option<(u64, String)>> = None;
    found
        .into_iter()
        .map(|(slot, name)| {
            let device = Path::new("/sys/bus/pci/devices").join(&slot);
            let driver = fs::read_link(device.join("driver"))
                .ok()
                .and_then(|link| link.file_name().map(|n| n.to_string_lossy().to_string()));
            let mut vram = read(device.join("mem_info_vram_total")).parse::<u64>().ok();
            let mut driver_label = driver.clone();
            if driver.as_deref() == Some("nvidia") {
                let smi = nvidia.get_or_insert_with(|| {
                    parse_nvidia_smi(
                        &run_command(&[
                            "nvidia-smi",
                            "--query-gpu=memory.total,driver_version",
                            "--format=csv,noheader,nounits",
                        ])
                        .1,
                    )
                });
                if let Some((memory, version)) = smi.clone() {
                    vram = vram.or(Some(memory));
                    driver_label = Some(format!("nvidia {version}"));
                }
            }
            Gpu {
                name,
                vram: vram.filter(|bytes| *bytes > 0),
                driver: driver_label,
            }
        })
        .collect()
}

// ── Disk / Disco ─────────────────────────────────────────────

// The whole disk under the root filesystem / El disco entero bajo el sistema de archivos raíz
fn boot_disk() -> Option<Disk> {
    let source = run_command(&["findmnt", "-no", "SOURCE", "/"]).1;
    let source = source.split('[').next()?.trim().to_string();
    if !source.starts_with("/dev/") {
        return None;
    }
    let tree = run_command(&["lsblk", "-nspo", "NAME,TYPE", &source]).1;
    let disk = tree.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let name = parts.next()?.trim_start_matches(|c: char| c != '/');
        (parts.next()? == "disk").then(|| name.to_string())
    })?;
    let details = run_command(&["lsblk", "-ndbo", "SIZE,ROTA,MODEL", &disk]).1;
    parse_lsblk_disk(&details)
}

fn parse_lsblk_disk(text: &str) -> Option<Disk> {
    let mut parts = text.split_whitespace();
    let size = parts.next()?.parse().ok()?;
    let rotational = parts.next()? == "1";
    Some(Disk {
        model: parts.collect::<Vec<_>>().join(" "),
        size,
        ssd: !rotational,
    })
}

fn hyprland_version() -> Option<String> {
    let json = run_command(&["hyprctl", "version", "-j"]).1;
    let value = serde_json::from_str::<serde_json::Value>(&json).ok()?;
    value["version"]
        .as_str()
        .or_else(|| value["tag"].as_str())
        .map(|version| version.trim_start_matches('v').to_string())
}

pub fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / 1024f64.powi(3))
}

// Disks are sold in decimal gigabytes / Los discos se venden en gigabytes decimales
pub fn disk_gb(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 1000.0 {
        format!("{:.1} TB", gb / 1000.0)
    } else {
        format!("{gb:.0} GB")
    }
}

pub fn gpu_label(gpu: &Gpu) -> String {
    match gpu.vram {
        Some(bytes) => format!("{} {:.0} GB", gpu.name, bytes as f64 / 1024f64.powi(3)),
        None => gpu.name.clone(),
    }
}

// Leaves out the user and host names / No incluye el nombre del usuario ni del equipo
pub fn report(info: &SystemInfo) -> String {
    let mut lines = vec![
        format!("HyprDesk {}", env!("CARGO_PKG_VERSION")),
        format!("OS: {} {}", info.distro_name, info.distro_version),
        format!("Kernel: {}", info.kernel),
        format!(
            "Hyprland: {} ({})",
            info.hyprland.as_deref().unwrap_or("?"),
            if info.lua { "lua" } else { "hyprlang" }
        ),
        format!("CPU: {} ({} cores, {} threads)", info.cpu, info.cores, info.threads),
    ];
    lines.extend(info.gpus.iter().map(|gpu| {
        let driver = gpu.driver.as_deref().map(|d| format!(" ({d})")).unwrap_or_default();
        format!("GPU: {}{driver}", gpu_label(gpu))
    }));
    lines.push(format!(
        "Memory: {} / {}",
        gib(info.memory_used),
        gib(info.memory_total)
    ));
    lines.extend(info.monitors.iter().map(|monitor| format!("Monitor: {monitor}")));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_lspci_names() {
        let text = r#"0000:01:00.0 "VGA compatible controller" "NVIDIA Corporation" "GA106 [GeForce RTX 3060 Lite Hash Rate]" -ra1 -p00 "Gigabyte" "Device 4074"
0000:00:02.0 "VGA compatible controller" "Intel Corporation" "Alder Lake-P GT2 [Iris Xe Graphics]" -r0c "Lenovo" "Device 3b2e"
0000:00:1f.3 "Audio device" "Intel Corporation" "Alder Lake PCH-P High Definition Audio Controller" "Lenovo" "Device 3b2e"
0000:05:00.0 "Display controller" "Advanced Micro Devices, Inc. [AMD/ATI]" "Rembrandt" "Lenovo" "Device 3b2e""#;
        let found = parse_lspci(text);
        let names: Vec<&str> = found.iter().map(|(_, name)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "NVIDIA GeForce RTX 3060 Lite Hash Rate",
                "Intel Iris Xe Graphics",
                "AMD Rembrandt"
            ]
        );
        assert_eq!(found[0].0, "0000:01:00.0");
    }

    #[test]
    fn reads_cpu_nvidia_and_disk() {
        let cpuinfo = "processor\t: 0\nmodel name\t: AMD Ryzen 5 5500\nphysical id\t: 0\ncpu cores\t: 6\n\nprocessor\t: 1\nphysical id\t: 0\ncpu cores\t: 6\n";
        assert_eq!(cpu_model(cpuinfo), "AMD Ryzen 5 5500");
        assert_eq!(physical_cores(cpuinfo), Some(6));
        assert_eq!(
            parse_nvidia_smi("12288, 615.71.09\n"),
            Some((12288 * 1024 * 1024, "615.71.09".into()))
        );
        let disk = parse_lsblk_disk("240057409536    0 KINGSTON SA400S37240G\n").unwrap();
        assert_eq!((disk.model.as_str(), disk.ssd), ("KINGSTON SA400S37240G", true));
        assert_eq!(disk_gb(disk.size), "240 GB");
    }

    #[test]
    fn reads_memory_disk_and_os() {
        let meminfo = "MemTotal:       32716084 kB\nMemFree:        12607824 kB\nMemAvailable:   23995164 kB\n";
        assert_eq!(parse_meminfo(meminfo), (32716084 * 1024, (32716084 - 23995164) * 1024));
        assert_eq!(
            parse_df("     1B-blocks         Used\n 237279117312 139452219392\n"),
            (237279117312, 139452219392)
        );
        let os = "NAME=\"Fedora Linux\"\nVERSION=\"44 (Workstation Edition)\"\n";
        assert_eq!(os_field(os, "NAME=").as_deref(), Some("Fedora Linux"));
        assert_eq!(os_field(os, "VERSION=").as_deref(), Some("44 (Workstation Edition)"));
        assert!(is_filler("To Be Filled By O.E.M."));
        assert!(!is_filler("ThinkPad T14"));
    }

    #[test]
    fn only_filled_corners_count_as_square() {
        let size = 16;
        let mut rgba = vec![255u8; (size * size * 4) as usize];
        assert!(is_square(&rgba, size));
        rgba[((2 * size + 2) * 4 + 3) as usize] = 0;
        assert!(!is_square(&rgba, size));
    }

    #[test]
    fn real_logo_is_drawn_when_present() {
        if let Some(path) = find_logo(&logo_names(&read("/etc/os-release"))) {
            let logo = draw_logo(&path).expect("logo drawn");
            eprintln!("{} -> {:?}", path.display(), logo);
        }
    }

    #[test]
    fn logo_names_follow_the_distro_id() {
        let arch = "NAME=\"Arch Linux\"\nID=arch\nLOGO=archlinux-logo\n";
        assert_eq!(
            logo_names(arch),
            [
                "archlinux-logo",
                "arch-logo-icon",
                "arch-logo",
                "distributor-logo-arch",
                "arch"
            ]
        );
        assert_eq!(logo_names("NAME=Mystery\n"), Vec::<String>::new());
    }

    #[test]
    fn the_report_leaves_out_the_hostname() {
        let info = SystemInfo {
            hostname: "secret-host".into(),
            distro_name: "Fedora".into(),
            ..Default::default()
        };
        let text = report(&info);
        assert!(text.contains("OS: Fedora") && !text.contains("secret-host"));
    }
}
