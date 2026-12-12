<p align="right"><a href="../CHANGELOG.md">English</a></p>

# Historial de versiones

## 1.1.3

HyprDesk pasa a ser software libre con licencia GPL-3.0.

- Las versiones modificadas que se distribuyan deben mantener la atribución a Besori.
- Se incluyen las licencias de la fuente y de los iconos.

## 1.1.2

Ya se pueden replicar monitores.

- Nuevo paquete en Copr para Fedora, que se actualiza junto al resto del sistema.
- La barra lateral se ve igual en todas las tarjetas gráficas.

## 1.1.1

HyprDesk se publica en crates.io y se puede instalar con `cargo install hyprdesk`.

## 1.1.0

Nueva página de Apariencia con vista previa en vivo.

- Tema claro u oscuro para las apps GTK y Qt.
- Grosor del borde, redondeo de esquinas y espacio entre ventanas.
- Bordes de un color o en degradado de hasta 4 colores.
- Bordes con los colores de tu fondo de pantalla, usando wallust o pywal.
- Desenfoque, sombras y atenuado de ventanas inactivas.
- Brillo y modo noche pasan a la misma página.
- Al arrastrar un monitor se aplican los mismos límites que en los campos X e Y.
- Nuevo diseño de la barra lateral.

## 1.0.6

El modo noche ya no necesita programas externos.

- Si tienes hyprsunset instalado se usa ese en lugar del daemon propio, con wlsunset como respaldo.
- Si hyprsunset ya está abierto, HyprDesk aprovecha esa instancia en lugar de abrir otra.
- El instalador solo añade hyprsunset o wlsunset si no tienes ninguno.
- Probado en Fedora 44 y Ubuntu 26.04 con Hyprland 0.56.2.

## 1.0.5

Compatible con hyprland.lua.

- HyprDesk guarda sus ajustes en `~/.config/hypr/hyprdesk.conf` o `hyprdesk.lua` sin tocar tus archivos.
- Los ajustes de versiones anteriores se trasladan solos la primera vez, con copia de seguridad.
- Si Hyprland rechaza un cambio, se revierte automáticamente.
- Aviso cuando tu configuración sobrescribe un ajuste de HyprDesk.
- Corregido el modo noche con wlsunset.
- Nuevo diseño del aviso de actualización y de la etiqueta del monitor principal.

## 1.0.4

Mejoras en la colocación de monitores.

- El arrastre es más suave y tiene en cuenta la escala de cada monitor.
- Los monitores ya no se pueden solapar.
- Los campos de posición solo aceptan valores válidos.
- Los desplegables ya no se cierran solos cuando se actualiza la pantalla.
- El nombre visible se valida antes de guardarse.
- Corregida la confirmación de la temperatura del modo noche.
- Corregidos fallos del instalador rápido y de la compilación desde el código fuente.

## 1.0.3

Nuevo script de desinstalación.

- `scripts/uninstall.sh` también elimina el paquete del sistema si instalaste el .deb o el .rpm.
- El modo noche se restaura al arrancar también en portátiles.

## 1.0.2

El brillo y el modo noche se pueden restaurar al iniciar sesión.

- Nuevas opciones `--version` y `--help`.
- El aviso de actualización muestra el número de la nueva versión.

## 1.0.1

Los paquetes .deb y .rpm añaden HyprDesk al lanzador de aplicaciones.

## 1.0.0

Primera versión pública.

- Brillo, con brightnessctl o ajuste gamma.
- Modo noche de 1000 a 6500 K.
- Monitores que se colocan arrastrando, con resolución, frecuencia, posición, orientación, escala y monitor principal.
- Opacidad de ventanas, global o por aplicación.
- Perfil con foto, nombre, idioma de la app y locale del sistema.
