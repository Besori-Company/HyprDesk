<p align="right"><a href="../README.md">English</a></p>

<p align="center">
  <img src="screenshots/Banner.png" width="595" alt="HyprDesk">
</p>

<p align="center">
  <strong>HyprDesk de Besori</strong> es un centro de control nativo para <a href="https://hyprland.org">Hyprland</a>, escrito en Rust.<br>
  Ajusta brillo, modo noche, monitores, opacidad de ventanas, apariencia y perfil de usuario sin editar archivos de configuración.
</p>

<p align="center">
  <a href="https://besoricompany.com/pages/hyprdesk.html">besoricompany.com</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2024-3577B1?style=flat-square&color=3577B1"/>
  <img src="https://img.shields.io/badge/iced-0.14-3577B1?style=flat-square&color=3577B1"/>
  <img src="https://img.shields.io/badge/Hyprland-3577B1?style=flat-square&color=3577B1"/>
  <img src="https://img.shields.io/badge/Licencia-GPL--3.0-3577B1?style=flat-square&color=3577B1"/>
</p>

---

## <img src="icons/grid.svg" width="32" align="absmiddle" alt=""> Funcionalidades

### Brillo
Controla el brillo de tu pantalla en tiempo real. Detecta automáticamente el mejor método disponible (`brightnessctl` o ajuste gamma), y puede restaurar el último valor en cada arranque mediante `exec-once`.

### Modo noche
Reduce la fatiga visual bajando la temperatura de color (1000–6500 K). Funciona sin instalar nada más, con el daemon de noche propio de HyprDesk. Si tienes `hyprsunset` se usa ese, y `wlsunset` queda como respaldo.

### Monitores
Gestión completa de monitores desde un único panel:
- **Canvas de arrastre**, mueve los monitores visualmente, las posiciones se pegan a los bordes automáticamente
- Selector de resolución y frecuencia de refresco
- Posición (X / Y), orientación y escala por monitor
- Establece cualquier monitor como principal (asigna el workspace 1)

### Opacidad
Ajusta la transparencia de las ventanas sin editar tus propios archivos de configuración:
- Opacidad global para ventanas activas e inactivas
- Overrides por aplicación, elige entre las apps abiertas o escribe la clase manualmente

### Apariencia
Cambia el aspecto de tu escritorio, con una vista previa de las ventanas en vivo:
- Tema claro / oscuro de GTK y Qt en todo el sistema
- Grosor del borde, redondeo de esquinas y espacio entre ventanas
- Color del borde activo e inactivo, de un solo color o un degradado de hasta 4 colores con cualquier ángulo
- Colores del fondo de pantalla con `wallust`: los bordes siguen la paleta de tu fondo, mezclada con colores fijos si quieres
- Desenfoque, sombras y atenuado de las ventanas inactivas

### Perfil
Personaliza tu entorno de escritorio:
- Cambia tu foto de perfil con herramienta de recorte integrada
- Edita tu nombre de usuario
- Cambia el idioma de la app (Español / Inglés)
- Cambia el locale del sistema

---

## <img src="icons/image.svg" width="32" align="absmiddle" alt=""> Capturas

### Brillo y modo noche
![Brillo y modo noche](screenshots/es/brightness.png)

### Monitores
![Monitores](screenshots/es/monitors.png)

### Opacidad
![Opacidad](screenshots/es/opacity.png)

### Apariencia
![Apariencia](screenshots/es/appearance.png)

### Perfil
![Perfil](screenshots/es/profile.png)

---

## <img src="icons/download.svg" width="32" align="absmiddle" alt=""> Instalación

### Instalación rápida (todas las distros)

```bash
curl -fsSL https://raw.githubusercontent.com/Besori-Company/HyprDesk/main/scripts/install.sh | bash
```

Descarga el último binario precompilado y lo configura todo. No requiere Rust.

---

### Arch / Manjaro (AUR)

> **Próximamente** — el paquete todavía no está en el AUR. Usa mientras tanto la instalación rápida de arriba.

```bash
yay -S hyprdesk
# o
paru -S hyprdesk
```

---

### Debian / Ubuntu

```bash
curl -LO https://github.com/Besori-Company/HyprDesk/releases/latest/download/hyprdesk_amd64.deb
sudo dpkg -i hyprdesk_amd64.deb
```

---

### Fedora (Copr)

```bash
sudo dnf copr enable besori/hyprdesk
sudo dnf install hyprdesk
```

Las actualizaciones llegan con `sudo dnf upgrade`.

---

### Fedora / RHEL (.rpm)

```bash
sudo dnf install https://github.com/Besori-Company/HyprDesk/releases/latest/download/hyprdesk_x86_64.rpm
```

---

### Compilar desde el código fuente

```bash
git clone https://github.com/Besori-Company/HyprDesk.git
cd HyprDesk
./scripts/install.sh
```

Requiere la cadena de herramientas Rust (`rustup`) y una GPU con soporte Vulkan.

---

**Dependencias** (instaladas automáticamente por el instalador):
- `brightnessctl`: Control de brillo por hardware
- `hyprsunset` / `wlsunset`: Modo noche. En cualquier distro se usa hyprsunset si está instalado, si no el daemon propio de HyprDesk, con wlsunset como respaldo. Si no hay ninguno el instalador añade uno por si acaso, hyprsunset donde tu distro lo tenga y wlsunset si no
- `hyprctl`: Gestión de monitores y opacidad (incluido con Hyprland)
- `polkit` (`pkexec`): Escalado de privilegios para el perfil (nombre de usuario y locale)
- `glib2` (`gdbus`): AccountsService D-Bus para avatar y nombre de usuario
- `accountsservice`: Daemon del sistema para la gestión de cuentas de usuario (avatar y nombre)

## <img src="icons/trash.svg" width="32" align="absmiddle" alt=""> Desinstalación

```bash
curl -fsSL https://raw.githubusercontent.com/Besori-Company/HyprDesk/main/scripts/uninstall.sh | bash
```

O si tienes el repositorio clonado: `./scripts/uninstall.sh`

---

## <img src="icons/check.svg" width="32" align="absmiddle" alt=""> Compatibilidad

Probado en Fedora Linux 44 y Ubuntu 26.04 con Hyprland 0.56.2, tanto con `hyprland.conf` como con `hyprland.lua`. Los ajustes se aplican en vivo mediante `hyprctl` y se guardan en el fichero propio de HyprDesk, `~/.config/hypr/hyprdesk.conf` (o `hyprdesk.lua`), cargado con una sola línea al final de tu config. Tus propios archivos no se reescriben (solo una vez, con copia de seguridad, para traer lo que escribieron versiones anteriores), y un cambio que Hyprland rechace se deshace automáticamente.

---

## <img src="icons/file.svg" width="32" align="absmiddle" alt=""> Licencia

Copyright (C) 2026 Besori Company. HyprDesk es software libre bajo la [GNU General Public License v3.0](../LICENSE) (GPL-3.0-only), sin garantía. Tienes un [resumen en español](LICENSE.es.md).

**Atribución.** Según las secciones 7(b) y 7(c) de la GPL, quien distribuya HyprDesk, modificado o no, debe conservar los avisos de copyright y esta atribución de autoría, en el README y en los avisos legales que muestre el programa:

> Based on [HyprDesk by Besori Company](https://github.com/Besori-Company/HyprDesk)

Las versiones modificadas también deben indicar claramente que son distintas del original.

**Nombre y logo.** La licencia cubre el código, no la marca. Según la sección 7(e) de la GPL, no se concede permiso para usar como marca el nombre "HyprDesk by Besori", el nombre Besori ni sus logos, salvo para la atribución anterior. Las versiones modificadas deben usar otro nombre y otro logo.

La fuente Nunito se distribuye bajo la [SIL Open Font License 1.1](../assets/fonts/OFL.txt). Iconos de Feather y Lucide, [MIT e ISC](../assets/icons/ICONS-LICENSE.txt).
