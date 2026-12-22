# OnOffScreens 3.0.0 — AppImages

OnOffScreens 3.0.0 añade soporte para **Hyprland** además de **KDE Plasma**, con
detección automática del escritorio, reglas en vivo, restauración del último
perfil al iniciar sesión y una bandeja nativa que se abre con clic izquierdo o
derecho.

## Novedades de 3.0.0

- **Hyprland y KDE Plasma** en la misma AppImage. El escritorio se detecta en
  tiempo de ejecución y se puede forzar con `ONOFFSCREENS_BACKEND=kde` o
  `ONOFFSCREENS_BACKEND=hyprland`.
- **Reglas de Hyprland en vivo** mediante `hyprctl` (`hl.monitor` en Hyprland
  0.57+ con Lua o `hyprctl keyword monitor` con Hyprlang), sin escribir ni pisar
  archivos de configuración. Funciona con cualquier shell o configuración, incluida
  DMS.
- **Perfiles estables en Hyprland** con IDs basados en el hash MD5 del EDID y
  selectores `desc:` cuando no son ambiguos. Los ajustes de cada monitor (modo,
  escala, rotación, VRR, profundidad de color y color/SDR) se guardan en
  `~/.local/state/onoffscreens/hyprland.json` y se restauran al encenderlo de nuevo.
- **Restauración al inicio de sesión** del último perfil en Hyprland, incluidas las
  recargas de configuración que hacen las shells como DMS durante los primeros
  segundos de la sesión.
- **Bandeja nativa StatusNotifierItem** con `ItemIsMenu = true`: el menú se abre
  con clic izquierdo y con clic derecho en KDE Plasma y DMS, sin depender de
  `libayatana-appindicator`.
- **Configuración de pantallas adaptada:** KDE abre el panel de Plasma; Hyprland
  abre `nwg-displays` si está instalado o el archivo de configuración activo.
- **KDE Plasma mantiene su comportamiento** y se añaden textos de Hyprland en
  español, catalán e inglés en interfaz, bandeja, notificaciones y CLI.

## Descargas

Dos versiones para **x86_64**, ambas generadas desde el mismo código:

| Versión | Tamaño | Librerías | Recomendada para |
|---|---|---|---|
| `OnOffScreens_3.0.0_amd64-full.AppImage` | ~100 MB | Incluye GTK y WebKitGTK; bandeja integrada | Cualquier distro, incluida Ubuntu 22.04 |
| `OnOffScreens_3.0.0_amd64-portable.AppImage` | ~3,5 MB | Usa GTK/WebKitGTK del sistema; bandeja integrada | Arch/CachyOS y sistemas actualizados |

Las dos están compiladas sobre Ubuntu 22.04 y requieren como máximo **glibc 2.35**.

## Ejecutar

```bash
chmod +x OnOffScreens_3.0.0_amd64-full.AppImage
./OnOffScreens_3.0.0_amd64-full.AppImage
```

o la ligera:

```bash
chmod +x OnOffScreens_3.0.0_amd64-portable.AppImage
./OnOffScreens_3.0.0_amd64-portable.AppImage
```

Solo el icono de bandeja:

```bash
./OnOffScreens_3.0.0_amd64-full.AppImage --tray
```

## Requisitos

Las dos necesitan **KDE Plasma 5.27+ / 6.x** con `kscreen` (`kscreen-doctor`) o
**Hyprland** con `hyprctl` para detectar y aplicar perfiles. El escritorio se
detecta automáticamente; se puede forzar con `ONOFFSCREENS_BACKEND=kde` o
`ONOFFSCREENS_BACKEND=hyprland`.

La bandeja es nativa (StatusNotifierItem) y va integrada en el binario. Plasma la
soporta directamente; en Hyprland necesitas una bandeja compatible (DMS funciona
tal cual; Waybar u otro panel con soporte StatusNotifierItem también).

La versión **portable/ligera** necesita además las librerías del sistema:

- Arch/CachyOS: `sudo pacman -S webkit2gtk-4.1 gtk3`
- Ubuntu/Debian: `sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0`
- Fedora: `sudo dnf install webkit2gtk4.1 gtk3`

En Ubuntu 24.04, si no tienes FUSE: `sudo apt install libfuse2t64` o ejecuta el
AppImage con `--appimage-extract-and-run`.

## Verificar

```bash
sha256sum -c OnOffScreens_3.0.0_amd64-full.AppImage.sha256
sha256sum -c OnOffScreens_3.0.0_amd64-portable.AppImage.sha256
```

## Notas

- OnOffScreens no cambia resolución, frecuencia, escala, rotación ni HDR: solo
  enciende/apaga salidas y las recoloca. En Hyprland guarda y restaura los ajustes
  actuales de cada monitor.
- En Hyprland las reglas se aplican en vivo y no se escriben en la configuración.
  Tras un `hyprctl reload` manual hay que volver a aplicar un perfil; con el
  arranque automático activado se restaura solo al iniciar sesión, incluso después
  de las recargas de configuración de shells como DMS.
- Documentación completa, capturas y solución de problemas:
  [README.md](https://github.com/pabeernosmatao/OnOffScreens#readme) ·
  [README.es.md](https://github.com/pabeernosmatao/OnOffScreens/blob/main/README.es.md).
