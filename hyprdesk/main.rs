// Copyright (C) 2026 Besori Company, GPL-3.0-only, attribution terms in README.md
// Copyright (C) 2026 Besori Company, GPL-3.0-only, condiciones de atribución en README.md

// Entry point: handles command-line flags, then starts the UI.
// Punto de entrada: atiende las opciones de terminal y luego arranca la UI.

mod backend;
mod config;
mod i18n;
mod ui;

const VERSION: &str = concat!("HyprDesk v", env!("CARGO_PKG_VERSION"));

fn main() -> iced::Result {
    if let Some(arg) = std::env::args().nth(1) {
        // Internal: the night light daemon / Interno: el daemon de luz nocturna
        if arg == backend::features::brightness::gamma_daemon::FLAG {
            let values: Vec<String> = std::env::args().skip(2).collect();
            std::process::exit(backend::features::brightness::gamma_daemon::run(&values));
        }
        // Help uses the app language / La ayuda usa el idioma de la app
        i18n::set_language(&config::load_config().app_lang);
        match arg.as_str() {
            "-V" | "--version" => println!("{VERSION}"),
            "-h" | "--help" => println!("{}", help()),
            other => {
                eprintln!("{}", i18n::t("cli_unknown").replace("{}", other));
                eprintln!("{}", help());
                std::process::exit(2);
            }
        }
        return Ok(());
    }
    ui::run()
}

fn help() -> String {
    use i18n::t;
    format!(
        "{VERSION}\n{}\n\n{}\n\n  -V, --version   {}\n  -h, --help      {}\n\n{}",
        t("cli_description"),
        t("cli_usage"),
        t("cli_opt_version"),
        t("cli_opt_help"),
        t("cli_no_args"),
    )
}
