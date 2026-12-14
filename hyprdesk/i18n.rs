// Translations, English and Spanish.
// Traducciones, inglés y español.

use std::collections::HashMap;
use std::sync::OnceLock;

static CURRENT_LANGUAGE: std::sync::OnceLock<std::sync::Mutex<String>> = OnceLock::new();

pub fn set_language(lang: &str) {
    let current = CURRENT_LANGUAGE.get_or_init(|| std::sync::Mutex::new("en".into()));
    *current.lock().unwrap() = lang.to_string();
}

pub fn current_language() -> String {
    CURRENT_LANGUAGE
        .get_or_init(|| std::sync::Mutex::new("en".into()))
        .lock()
        .unwrap()
        .clone()
}

pub fn t(key: &str) -> String {
    let lang = current_language();
    strings(&lang)
        .get(key)
        .or_else(|| strings("en").get(key))
        .map(|text| text.to_string())
        .unwrap_or_else(|| key.to_string())
}

fn strings(lang: &str) -> &'static HashMap<&'static str, &'static str> {
    static EN: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    static ES: OnceLock<HashMap<&str, &str>> = OnceLock::new();

    match lang {
        "es" => ES.get_or_init(|| {
            let mut table = HashMap::new();
            table.insert("nav_brightness", "Brillo y noche");
            table.insert("nav_monitors", "Monitores");
            table.insert("nav_opacity", "Opacidad");
            table.insert("nav_appearance", "Apariencia");
            table.insert("nav_profile", "Perfil");
            table.insert("sidebar_search", "Buscar");
            table.insert("sidebar_no_results", "Sin resultados");
            table.insert("nav_sound", "Sonido");
            table.insert(
                "sound_missing",
                "No hay servidor de sonido, instala PipeWire o PulseAudio",
            );
            table.insert("section_output", "Salida");
            table.insert("section_input", "Entrada");
            table.insert("row_output_device", "Altavoces o cascos");
            table.insert("row_input_device", "Micrófono");
            table.insert("row_volume", "Volumen");
            table.insert("section_apps", "Aplicaciones");
            table.insert("sound_no_apps", "Ninguna aplicación está sonando");
            table.insert("toast_sound_failed", "No se pudo cambiar el sonido");
            table.insert("nav_system", "Equipo");
            table.insert("label_version", "Versión");
            table.insert("row_model", "Equipo");
            table.insert("row_hostname", "Nombre");
            table.insert("unit_cores", "núcleos");
            table.insert("label_up_to", "hasta");
            table.insert("label_config_in", "configuración en");
            table.insert("btn_copy_report", "Copiar informe");
            table.insert("toast_report_copied", "Informe copiado, sin tu nombre ni el del equipo");
            table.insert("row_cpu", "Procesador");
            table.insert("unit_threads", "hilos");
            table.insert("row_gpu", "Gráficos");
            table.insert("row_memory", "Memoria");
            table.insert("row_disk", "Disco de arranque");
            table.insert("row_battery", "Batería");
            table.insert("battery_charging", "cargando");
            table.insert("row_kernel", "Kernel");
            table.insert("row_uptime", "Encendido");
            table.insert("row_monitors", "Pantallas");
            table.insert("detail_in_use", "en uso");
            table.insert("detail_used", "ocupado");
            table.insert("title_brightness", "Brillo y modo noche");
            table.insert("title_monitors", "Monitores");
            table.insert("title_opacity", "Opacidad de ventanas");
            table.insert("title_appearance", "Apariencia");
            table.insert("title_profile", "Perfil");
            table.insert("section_main_display", "Pantalla principal");
            table.insert("row_brightness", "Brillo de pantalla");
            table.insert("section_autostart", "Inicio automático");
            table.insert("row_restore_startup", "Restaurar al iniciar");
            table.insert(
                "row_restore_startup_sub",
                "Se guarda en el fichero de HyprDesk y se aplica en cada arranque",
            );
            table.insert("section_night_light", "Luz nocturna");
            table.insert("row_enable_night", "Activar modo noche");
            table.insert("row_enable_night_sub", "Reduce la temperatura de color por las noches");
            table.insert("row_color_temp", "Temperatura de color");
            table.insert(
                "row_color_temp_sub",
                "Valores bajos, más cálido · valores altos, más frío",
            );
            table.insert("section_system_theme", "Tema del sistema");
            table.insert("row_dark_mode", "Modo oscuro");
            table.insert(
                "row_dark_mode_sub",
                "Cambia el tema claro/oscuro de GTK y Qt en todo el sistema",
            );
            table.insert("choice_light", "Claro");
            table.insert("choice_dark", "Oscuro");
            table.insert(
                "row_gsettings_missing_sub",
                "Instala gsettings (glib2) para cambiar el tema del sistema.",
            );
            table.insert("row_border_size", "Grosor del borde");
            table.insert("row_border_size_sub", "Ancho del borde activo/inactivo de las ventanas");
            table.insert("row_rounding", "Redondeo de esquinas");
            table.insert("row_rounding_sub", "Radio de las esquinas de las ventanas");
            table.insert("row_active_border_color", "Borde activo");
            table.insert("row_inactive_border_color", "Borde inactivo");
            table.insert("row_dynamic_border_color", "Colores del fondo de pantalla");
            table.insert("section_windows", "Ventanas");
            table.insert("row_gaps_in", "Espacio entre ventanas");
            table.insert("row_gaps_in_sub", "Separación entre ventanas que comparten pantalla");
            table.insert("row_gaps_out", "Margen con la pantalla");
            table.insert(
                "row_gaps_out_sub",
                "Separación entre las ventanas y los bordes de la pantalla",
            );
            table.insert("section_border_colors", "Colores del borde");
            table.insert("row_gradient_angle", "Ángulo del degradado");
            table.insert(
                "row_gradient_angle_sub",
                "Dirección en la que se mezclan los colores del borde",
            );
            table.insert("tip_add_color", "Añadir color");
            table.insert("tip_remove_color", "Quitar el color seleccionado");
            table.insert("row_custom_color", "Color personalizado");
            table.insert("section_effects", "Efectos");
            table.insert("row_blur", "Desenfoque");
            table.insert(
                "row_blur_sub",
                "Difumina lo que queda detrás de ventanas y paneles transparentes",
            );
            table.insert("row_shadow", "Sombras");
            table.insert("row_shadow_sub", "Dibuja una sombra bajo las ventanas");
            table.insert("row_dim_inactive", "Atenuar ventanas inactivas");
            table.insert(
                "row_dim_inactive_sub",
                "Oscurece un poco las ventanas que no tienen el foco",
            );
            table.insert(
                "row_dynamic_border_color_sub",
                "Sigue la paleta generada por wallust a partir de tu fondo de pantalla",
            );
            table.insert(
                "toast_appearance_failed",
                "No se pudo escribir la configuración de apariencia",
            );
            table.insert("section_resolution", "Resolución y frecuencia");
            table.insert("section_position", "Posición");
            table.insert("section_mirror", "Replicar");
            table.insert("row_mirror_sub", "Muestra lo mismo que otro monitor");
            table.insert("mirror_off", "No replicar");
            table.insert(
                "row_position_sub",
                "Coordenadas en píxeles desde la esquina superior izquierda",
            );
            table.insert("row_pos_x", "X");
            table.insert("row_pos_y", "Y");
            table.insert("section_orientation", "Orientación");
            table.insert("section_scale", "Escala");
            table.insert("btn_apply_monitor", "Aplicar");
            table.insert("toast_monitor_applied", "Configuración de monitor aplicada");
            table.insert("toast_monitor_failed", "No se pudo aplicar la configuración");
            table.insert("toast_monitor_overlap", "Esa posición se solapa con {}");
            table.insert("monitor_no_signal", "No se detectaron monitores");
            table.insert("section_primary", "Monitor principal");
            table.insert("row_primary", "Monitor principal");
            table.insert("btn_set_primary", "Establecer como principal");
            table.insert("chip_primary", "Principal");
            table.insert("toast_primary_set", "Monitor establecido como principal");
            table.insert("section_global_opacity", "Opacidad global");
            table.insert("row_active_opacity", "Ventana activa");
            table.insert("row_active_opacity_sub", "Opacidad cuando la ventana tiene el foco");
            table.insert("row_inactive_opacity", "Ventana inactiva");
            table.insert(
                "row_inactive_opacity_sub",
                "Opacidad cuando la ventana no tiene el foco",
            );
            table.insert("section_app_overrides", "Overrides por app");
            table.insert("add_override_open_apps", "Apps abiertas");
            table.insert("add_override_no_open", "No se detectaron ventanas abiertas");
            table.insert("add_override_all_added", "Todas las apps abiertas ya tienen override");
            table.insert("add_override_custom_placeholder", "o escribe una clase manualmente…");
            table.insert("btn_refresh", "Actualizar");
            table.insert("btn_add", "Añadir");
            table.insert("btn_remove", "Quitar");
            table.insert("toast_opacity_updated", "Opacidad aplicada");
            table.insert("toast_opacity_failed", "No se pudo escribir la configuración");
            table.insert("toast_night_failed", "No se pudo aplicar la luz nocturna");
            table.insert(
                "toast_config_migrated",
                "{n} ajustes de HyprDesk movidos a su propio fichero (copia en {path})",
            );
            table.insert("row_overridden", "Tu configuración de Hyprland pisa este ajuste");
            table.insert(
                "row_overridden_sub",
                "Algo lo vuelve a definir después del include de HyprDesk. Quítalo o deja el include al final.",
            );
            table.insert("toast_override_added", "Override añadido para {}");
            table.insert("toast_override_removed", "Override eliminado para {}");
            table.insert("toast_override_failed", "No se pudo escribir el override");
            table.insert("section_photo", "Foto de perfil");
            table.insert("btn_change_photo", "Cambiar foto");
            table.insert("section_user_info", "Información de usuario");
            table.insert("row_display_name", "Nombre mostrado");
            table.insert("row_display_name_sub", "Visible en el entorno de escritorio");
            table.insert("btn_apply", "Aplicar");
            table.insert("section_language", "Idioma");
            table.insert("row_app_language", "Idioma de la app");
            table.insert("row_app_language_sub", "Reinicia para aplicar");
            table.insert("row_system_language", "Idioma del sistema");
            table.insert("row_system_language_sub", "Cambia el locale del sistema");
            table.insert("toast_photo_updated", "Foto de perfil actualizada");
            table.insert("toast_photo_failed", "No se pudo cambiar la foto.");
            table.insert("toast_name_updated", "Nombre actualizado: {}");
            table.insert("toast_name_failed", "No se pudo cambiar el nombre.");
            table.insert("toast_name_empty", "El nombre no puede estar vacío");
            table.insert(
                "toast_locale_updated",
                "Idioma actualizado. Cierra sesión para aplicar.",
            );
            table.insert("toast_locale_failed", "No se pudo cambiar el idioma del sistema.");
            table.insert("dialog_crop_title", "Ajustar foto de perfil");
            table.insert("crop_zoom", "Zoom");
            table.insert("crop_pos_x", "Pos X");
            table.insert("crop_pos_y", "Pos Y");
            table.insert("btn_cancel", "Cancelar");
            table.insert("dialog_pick_title", "Seleccionar foto de perfil");
            table.insert("filter_images", "Imágenes");
            table.insert("localectl_unavailable", "localectl no disponible");
            table.insert("row_install_brightness", "Instala hyprsunset para control de brillo");
            table.insert(
                "row_install_brightness_sub",
                "Arch: sudo pacman -S hyprsunset\nFedora: sudo dnf install wlsunset",
            );
            table.insert("row_tool_missing", "Herramienta no encontrada");
            table.insert(
                "row_tool_missing_sub",
                "Instala hyprsunset o wlsunset para activar esta función.",
            );
            table.insert(
                "row_brightnessctl_missing_sub",
                "Instala brightnessctl para controlar el brillo.",
            );
            table.insert("row_hyprctl_missing_sub", "Instala Hyprland para activar esta función.");
            table.insert("active_method", "Método activo: {}");
            table.insert("dialog_keep_heading", "¿Mantener esta configuración?");
            table.insert("dialog_keep_body", "Revirtiendo en {} segundos...");
            table.insert("btn_keep", "Mantener");
            table.insert("btn_revert", "Revertir");
            table.insert("confirm_monitor", "¿Mantener la configuración de pantalla?");
            table.insert("confirm_brightness", "¿Mantener el brillo?");
            table.insert("confirm_night_temp", "¿Mantener la temperatura?");
            table.insert("confirm_opacity_active", "¿Mantener opacidad activa?");
            table.insert("confirm_opacity_inactive", "¿Mantener opacidad inactiva?");
            table.insert("confirm_border_size", "¿Mantener el grosor del borde?");
            table.insert("confirm_rounding", "¿Mantener el redondeo?");
            table.insert("confirm_gaps_in", "¿Mantener el espacio entre ventanas?");
            table.insert("confirm_gaps_out", "¿Mantener el margen con la pantalla?");
            table.insert("confirm_app_opacity", "¿Mantener opacidad de {}?");
            table.insert("toast_monitor_reverted", "Configuración revertida");
            table.insert("update_title", "Nueva versión");
            table.insert("update_available", "Actualizar a v{}");
            table.insert("confirm_pending", "¿Mantener todos los cambios?");

            // Terminal / Terminal
            table.insert("cli_description", "Panel de control de escritorio para Hyprland.");
            table.insert("cli_usage", "Uso: hyprdesk [OPCIÓN]");
            table.insert("cli_opt_version", "muestra la versión y sale");
            table.insert("cli_opt_help", "muestra esta ayuda y sale");
            table.insert("cli_no_args", "Sin ninguna opción, abre la interfaz gráfica.");
            table.insert("cli_unknown", "Opción desconocida: {}");
            table
        }),
        _ => EN.get_or_init(|| {
            let mut table = HashMap::new();
            table.insert("nav_brightness", "Brightness & night");
            table.insert("nav_monitors", "Monitors");
            table.insert("nav_opacity", "Opacity");
            table.insert("nav_appearance", "Appearance");
            table.insert("nav_profile", "Profile");
            table.insert("sidebar_search", "Search");
            table.insert("sidebar_no_results", "No results");
            table.insert("nav_sound", "Sound");
            table.insert("sound_missing", "No sound server found, install PipeWire or PulseAudio");
            table.insert("section_output", "Output");
            table.insert("section_input", "Input");
            table.insert("row_output_device", "Speakers or headphones");
            table.insert("row_input_device", "Microphone");
            table.insert("row_volume", "Volume");
            table.insert("section_apps", "Apps");
            table.insert("sound_no_apps", "No app is playing sound");
            table.insert("toast_sound_failed", "Could not change the sound");
            table.insert("nav_system", "Computer");
            table.insert("label_version", "Version");
            table.insert("row_model", "Computer");
            table.insert("row_hostname", "Name");
            table.insert("unit_cores", "cores");
            table.insert("label_up_to", "up to");
            table.insert("label_config_in", "config in");
            table.insert("btn_copy_report", "Copy report");
            table.insert(
                "toast_report_copied",
                "Report copied, without your name or the computer's",
            );
            table.insert("row_cpu", "Processor");
            table.insert("unit_threads", "threads");
            table.insert("row_gpu", "Graphics");
            table.insert("row_memory", "Memory");
            table.insert("row_disk", "Startup disk");
            table.insert("row_battery", "Battery");
            table.insert("battery_charging", "charging");
            table.insert("row_kernel", "Kernel");
            table.insert("row_uptime", "Uptime");
            table.insert("row_monitors", "Displays");
            table.insert("detail_in_use", "in use");
            table.insert("detail_used", "used");
            table.insert("title_brightness", "Brightness & night mode");
            table.insert("title_monitors", "Monitors");
            table.insert("title_opacity", "Window Opacity");
            table.insert("title_appearance", "Appearance");
            table.insert("title_profile", "Profile");
            table.insert("section_main_display", "Main display");
            table.insert("row_brightness", "Screen brightness");
            table.insert("section_autostart", "Autostart");
            table.insert("row_restore_startup", "Restore on startup");
            table.insert(
                "row_restore_startup_sub",
                "Saved in HyprDesk's own config file, applied on every start",
            );
            table.insert("section_night_light", "Night light");
            table.insert("row_enable_night", "Enable night mode");
            table.insert("row_enable_night_sub", "Reduces color temperature at night");
            table.insert("row_color_temp", "Color temperature");
            table.insert(
                "row_color_temp_sub",
                "Lower values are warmer · higher values are cooler",
            );
            table.insert("section_system_theme", "System theme");
            table.insert("row_dark_mode", "Dark mode");
            table.insert("row_dark_mode_sub", "Switches the system-wide GTK/Qt light/dark theme");
            table.insert("choice_light", "Light");
            table.insert("choice_dark", "Dark");
            table.insert(
                "row_gsettings_missing_sub",
                "Install gsettings (glib2) to change the system theme.",
            );
            table.insert("row_border_size", "Border size");
            table.insert("row_border_size_sub", "Width of the active/inactive window border");
            table.insert("row_rounding", "Corner rounding");
            table.insert("row_rounding_sub", "Corner radius of windows");
            table.insert("row_active_border_color", "Active border");
            table.insert("row_inactive_border_color", "Inactive border");
            table.insert("row_dynamic_border_color", "Wallpaper colors");
            table.insert("section_windows", "Windows");
            table.insert("row_gaps_in", "Gap between windows");
            table.insert("row_gaps_in_sub", "Space between windows that share the screen");
            table.insert("row_gaps_out", "Screen margin");
            table.insert("row_gaps_out_sub", "Space between windows and the edges of the screen");
            table.insert("section_border_colors", "Border colors");
            table.insert("row_gradient_angle", "Gradient angle");
            table.insert("row_gradient_angle_sub", "Direction in which the border colors blend");
            table.insert("tip_add_color", "Add color");
            table.insert("tip_remove_color", "Remove the selected color");
            table.insert("row_custom_color", "Custom color");
            table.insert("section_effects", "Effects");
            table.insert("row_blur", "Blur");
            table.insert("row_blur_sub", "Blurs what is behind transparent windows and panels");
            table.insert("row_shadow", "Shadows");
            table.insert("row_shadow_sub", "Draws a shadow under windows");
            table.insert("row_dim_inactive", "Dim inactive windows");
            table.insert("row_dim_inactive_sub", "Slightly darkens windows that are not focused");
            table.insert(
                "row_dynamic_border_color_sub",
                "Follows the palette wallust generates from your wallpaper",
            );
            table.insert("toast_appearance_failed", "Could not write appearance config");
            table.insert("section_resolution", "Resolution & refresh rate");
            table.insert("section_position", "Position");
            table.insert("section_mirror", "Mirror");
            table.insert("row_mirror_sub", "Shows the same as another monitor");
            table.insert("mirror_off", "Don't mirror");
            table.insert("row_position_sub", "Coordinates in pixels from the top-left corner");
            table.insert("row_pos_x", "X");
            table.insert("row_pos_y", "Y");
            table.insert("section_orientation", "Orientation");
            table.insert("section_scale", "Scale");
            table.insert("btn_apply_monitor", "Apply");
            table.insert("toast_monitor_applied", "Monitor settings applied");
            table.insert("toast_monitor_failed", "Could not apply monitor settings");
            table.insert("toast_monitor_overlap", "That position overlaps {}");
            table.insert("monitor_no_signal", "No monitors detected");
            table.insert("section_primary", "Primary monitor");
            table.insert("row_primary", "Primary monitor");
            table.insert("btn_set_primary", "Set as primary");
            table.insert("chip_primary", "Primary");
            table.insert("toast_primary_set", "Set as primary monitor");
            table.insert("section_global_opacity", "Global opacity");
            table.insert("row_active_opacity", "Active window");
            table.insert("row_active_opacity_sub", "Opacity when the window has focus");
            table.insert("row_inactive_opacity", "Inactive window");
            table.insert("row_inactive_opacity_sub", "Opacity when the window is unfocused");
            table.insert("section_app_overrides", "Per-app overrides");
            table.insert("add_override_open_apps", "Open apps");
            table.insert("add_override_no_open", "No open windows detected");
            table.insert("add_override_all_added", "All open apps already have an override");
            table.insert("add_override_custom_placeholder", "or type a class manually…");
            table.insert("btn_refresh", "Refresh");
            table.insert("btn_add", "Add");
            table.insert("btn_remove", "Remove");
            table.insert("toast_opacity_updated", "Opacity applied");
            table.insert("toast_opacity_failed", "Could not write opacity config");
            table.insert("toast_night_failed", "Could not apply the night light");
            table.insert(
                "toast_config_migrated",
                "Moved {n} HyprDesk settings to their own file (backup in {path})",
            );
            table.insert("row_overridden", "Your Hyprland config overrides this");
            table.insert(
                "row_overridden_sub",
                "Something sets it again after HyprDesk's include. Remove it or keep the include last.",
            );
            table.insert("toast_override_added", "Override added for {}");
            table.insert("toast_override_removed", "Override removed for {}");
            table.insert("toast_override_failed", "Could not write override");
            table.insert("section_photo", "Profile photo");
            table.insert("btn_change_photo", "Change photo");
            table.insert("section_user_info", "User information");
            table.insert("row_display_name", "Display name");
            table.insert("row_display_name_sub", "Visible in the desktop environment");
            table.insert("btn_apply", "Apply");
            table.insert("section_language", "Language");
            table.insert("row_app_language", "App language");
            table.insert("row_app_language_sub", "Restart to apply");
            table.insert("row_system_language", "System language");
            table.insert("row_system_language_sub", "Changes the system locale");
            table.insert("toast_photo_updated", "Profile photo updated");
            table.insert("toast_photo_failed", "Could not change the photo.");
            table.insert("toast_name_updated", "Name updated: {}");
            table.insert("toast_name_failed", "Could not change the name.");
            table.insert("toast_name_empty", "The name cannot be empty");
            table.insert("toast_locale_updated", "Language updated. Log out to apply.");
            table.insert("toast_locale_failed", "Could not change the system language.");
            table.insert("dialog_crop_title", "Adjust profile photo");
            table.insert("crop_zoom", "Zoom");
            table.insert("crop_pos_x", "Pos X");
            table.insert("crop_pos_y", "Pos Y");
            table.insert("btn_cancel", "Cancel");
            table.insert("dialog_pick_title", "Select profile photo");
            table.insert("filter_images", "Images");
            table.insert("localectl_unavailable", "localectl not available");
            table.insert("row_install_brightness", "Install hyprsunset for brightness control");
            table.insert(
                "row_install_brightness_sub",
                "Arch: sudo pacman -S hyprsunset\nFedora: sudo dnf install wlsunset",
            );
            table.insert("row_tool_missing", "Tool not found");
            table.insert(
                "row_tool_missing_sub",
                "Install hyprsunset or wlsunset to enable this feature.",
            );
            table.insert(
                "row_brightnessctl_missing_sub",
                "Install brightnessctl to control brightness.",
            );
            table.insert("row_hyprctl_missing_sub", "Install Hyprland to enable this feature.");
            table.insert("active_method", "Active method: {}");
            table.insert("dialog_keep_heading", "Keep this configuration?");
            table.insert("dialog_keep_body", "Reverting in {} seconds...");
            table.insert("btn_keep", "Keep");
            table.insert("btn_revert", "Revert");
            table.insert("confirm_monitor", "Keep display configuration?");
            table.insert("confirm_brightness", "Keep brightness?");
            table.insert("confirm_night_temp", "Keep temperature?");
            table.insert("confirm_opacity_active", "Keep active opacity?");
            table.insert("confirm_opacity_inactive", "Keep inactive opacity?");
            table.insert("confirm_border_size", "Keep border size?");
            table.insert("confirm_rounding", "Keep rounding?");
            table.insert("confirm_gaps_in", "Keep the gap between windows?");
            table.insert("confirm_gaps_out", "Keep the screen margin?");
            table.insert("confirm_app_opacity", "Keep opacity for {}?");
            table.insert("toast_monitor_reverted", "Configuration reverted");
            table.insert("update_title", "New version");
            table.insert("update_available", "Update to v{}");
            table.insert("confirm_pending", "Keep all changes?");

            // Terminal / Terminal
            table.insert("cli_description", "Desktop control panel for Hyprland.");
            table.insert("cli_usage", "Usage: hyprdesk [OPTION]");
            table.insert("cli_opt_version", "print the version and exit");
            table.insert("cli_opt_help", "print this help and exit");
            table.insert("cli_no_args", "With no options, opens the graphical interface.");
            table.insert("cli_unknown", "Unknown option: {}");
            table
        }),
    }
}
