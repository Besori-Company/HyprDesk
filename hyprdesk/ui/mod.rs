// User interface: app shell, pages and shared widgets.
// Interfaz: estructura de la app, páginas y widgets compartidos.

mod app;
mod background;
mod debounced;
mod pages;
mod shared;
pub mod theme;
pub mod widgets;

use iced::Size;

use app::App;
use theme::NUNITO;

// ── Entry point / Punto de entrada ───────────────────────────

pub fn run() -> iced::Result {
    let icon = {
        let raw = ::image::load_from_memory(include_bytes!("../../assets/icons/hyprdesk-ico.png"))
            .unwrap()
            .into_rgba8();
        let width = raw.width();
        let height = raw.height();
        iced::window::icon::from_rgba(raw.into_raw(), width, height).ok()
    };

    iced::application(App::new, App::update, App::view)
        .title("HyprDesk")
        .theme(App::theme)
        .antialiasing(true)
        .subscription(App::subscription)
        .font(include_bytes!("../../assets/fonts/Nunito-VariableFont_wght.ttf").as_slice())
        .default_font(NUNITO)
        .window(iced::window::Settings {
            size: Size::new(1100.0, 680.0),
            min_size: Some(Size::new(800.0, 500.0)),
            icon,
            #[cfg(target_os = "linux")]
            platform_specific: iced::window::settings::PlatformSpecific {
                application_id: "hyprdesk".to_string(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
