# OnOffScreens 5.1.0 — AppImages

OnOffScreens 5.1.0 añade perfiles multi-entorno, perfiles ocultos aplicables desde
cualquier escritorio, traducción de identificadores de pantalla entre KDE y el
resto de entornos, restauración del último perfil global al iniciar sesión y un
interruptor para mantener ese último perfil entre entornos o por separado. Incluye
el soporte de **GNOME**, **niri**, **KDE Plasma** e **Hyprland** de 5.0.

## Novedades de 5.1.0

- **GNOME, niri, KDE Plasma e Hyprland** en la misma AppImage. El escritorio se
  detecta en tiempo de ejecución y se puede forzar con `ONOFFSCREENS_BACKEND=kde`,
  `ONOFFSCREENS_BACKEND=hyprland`, `ONOFFSCREENS_BACKEND=gnome` o
  `ONOFFSCREENS_BACKEND=niri`.
- **Backend GNOME/Mutter por D-Bus** mediante `org.gnome.Mutter.DisplayConfig`
  (`GetCurrentState` y `ApplyMonitorsConfig`), sin herramientas externas ni
  edición de archivos de configuración.
- **Perfiles persistentes en GNOME.** La configuración se aplica con el modo
  persistente de Mutter, así que GNOME restaura las pantallas y posiciones
  elegidas tras cerrar y volver a iniciar sesión.
- **Perfiles estables y ajustes de monitor en GNOME** con IDs basados en el hash
  MD5 del EDID y normalización de conectores `HDMI-A-*` ↔ `HDMI-*`. El modo, la
  escala, la rotación, el modo de color y el rango RGB se guardan en
  `~/.local/state/onoffscreens/gnome.json` para volver a encender una pantalla
  desactivada con los mismos ajustes. Se conservan el monitor primario y el
  `layout-mode` raíz.
- **Sin reconfiguraciones innecesarias:** aplicar un perfil que ya coincide con
  la distribución actual no vuelve a configurar GNOME, y el resultado se verifica
  después de aplicar.
- **Backend niri por IPC** mediante `niri msg` (`--json outputs`, `output …`),
  sin editar `config.kdl` ni archivos de shells como DMS, Waybar o Noctalia. Los
  perfiles usan IDs basados en el EDID, los ajustes del monitor (modo, escala,
  rotación y VRR) se guardan en `~/.local/state/onoffscreens/niri.json` y el
  último perfil se restaura al iniciar sesión y tras recargas de configuración.
- **Perfiles para varios escritorios:** al crear o editar un perfil se marcan los
  entornos donde debe funcionar (KDE Plasma, Hyprland, GNOME y/o niri). La
  ventana, la bandeja y la CLI muestran los habilitados para el escritorio activo,
  y el botón **Mostrar ocultos** permite ver y aplicar los demás desde cualquier
  escritorio, habilitándolos también en él. Los identificadores de pantalla se
  traducen entre UUID de KDE y hashes del EDID para que el mismo perfil funcione
  entre entornos. Los perfiles antiguos se migran automáticamente.
- **Último perfil entre entornos:** un interruptor en la pantalla principal de
  Perfiles permite mantener el último perfil seleccionado entre todos los
  entornos (por defecto) o guardar el último perfil por separado en cada uno. Al
  iniciar sesión con el arranque automático se restaura también en KDE y GNOME,
  además de Hyprland y niri.
- **Configuración de pantallas adaptada:** GNOME abre
  `gnome-control-center display`; niri abre su `config.kdl` activo; KDE abre el
  panel de Plasma; Hyprland abre `nwg-displays` si está instalado o el archivo de
  configuración activo.
- **Reconfigurar pantallas** funciona también en GNOME y niri reaplicando la
  configuración actual.
- **Se mantiene el comportamiento de KDE Plasma e Hyprland** y se añaden textos de
  GNOME y niri en español, catalán e inglés en interfaz, bandeja, notificaciones y
  CLI.

## Descargas

Dos versiones para **x86_64**, ambas generadas desde el mismo código:

| Versión | Tamaño | Librerías | Recomendada para |
|---|---|---|---|
| `OnOffScreens_5.1.0_amd64-full.AppImage` | ~112 MB | Incluye GTK y WebKitGTK; bandeja integrada | Cualquier distro, incluida Ubuntu 22.04 |
| `OnOffScreens_5.1.0_amd64-portable.AppImage` | ~3,5 MB | Usa GTK/WebKitGTK del sistema; bandeja integrada | Arch/CachyOS y sistemas actualizados |

Las dos están compiladas sobre Ubuntu 22.04 y requieren como máximo **glibc 2.35**.

## Ejecutar

```bash
chmod +x OnOffScreens_5.1.0_amd64-full.AppImage
./OnOffScreens_5.1.0_amd64-full.AppImage
```

o la ligera:

```bash
chmod +x OnOffScreens_5.1.0_amd64-portable.AppImage
./OnOffScreens_5.1.0_amd64-portable.AppImage
```

Solo el icono de bandeja:

```bash
./OnOffScreens_5.1.0_amd64-full.AppImage --tray
```

## Requisitos

Las dos necesitan uno de estos escritorios para detectar y aplicar perfiles:

- **KDE Plasma 5.27+ / 6.x** con `kscreen` (`kscreen-doctor`).
- **Hyprland** con `hyprctl`.
- **GNOME** con Mutter (probado en GNOME Shell/Mutter 51.2, Wayland).
- **niri** con `niri msg` (probado en niri 26.04, Wayland).

El escritorio se detecta automáticamente; se puede forzar con
`ONOFFSCREENS_BACKEND=kde`, `ONOFFSCREENS_BACKEND=hyprland`,
`ONOFFSCREENS_BACKEND=gnome` o `ONOFFSCREENS_BACKEND=niri`.

La bandeja es nativa (StatusNotifierItem) y va integrada en el binario. Plasma la
soporta directamente; en Hyprland necesitas una bandeja compatible (DMS funciona
tal cual; Waybar u otro panel con soporte StatusNotifierItem también); en GNOME
necesitas la extensión AppIndicator u otro anfitrión compatible; en niri necesitas
un panel con soporte StatusNotifierItem (DMS, Waybar, Noctalia, etc.).

En GNOME, la configuración de pantallas desde la app abre
`gnome-control-center display`; instala `gnome-control-center` si no está
disponible.

La versión **portable/ligera** necesita además las librerías del sistema:

- Arch/CachyOS: `sudo pacman -S webkit2gtk-4.1 gtk3`
- Ubuntu/Debian: `sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0`
- Fedora: `sudo dnf install webkit2gtk4.1 gtk3`

En Ubuntu 24.04, si no tienes FUSE: `sudo apt install libfuse2t64` o ejecuta el
AppImage con `--appimage-extract-and-run`.

## Verificar

```bash
sha256sum -c OnOffScreens_5.1.0_amd64-full.AppImage.sha256
sha256sum -c OnOffScreens_5.1.0_amd64-portable.AppImage.sha256
```

## Notas

- OnOffScreens no cambia resolución, frecuencia, escala, rotación ni HDR: solo
  enciende/apaga salidas y las recoloca. En Hyprland guarda y restaura los ajustes
  actuales de cada monitor (modo, escala, rotación, VRR, profundidad de color y
  color); en GNOME guarda el modo, la escala, la rotación, el modo de color y el
  rango RGB.
- En GNOME la configuración se aplica de forma persistente mediante Mutter; con
  el arranque automático activado, OnOffScreens vuelve a aplicar el último perfil
  seleccionado tras iniciar sesión (igual que en KDE), especialmente si se eligió
  en otro entorno.
- En Hyprland y niri los cambios se aplican en vivo y no se escriben en la
  configuración. Tras un `hyprctl reload` o `niri msg action load-config-file`
  manual hay que volver a aplicar un perfil; con el arranque automático activado
  se restaura solo al iniciar sesión, incluso después de las recargas de
  configuración de shells como DMS.
- Documentación completa, capturas y solución de problemas:
  [README.md](https://github.com/pabeernosmatao/OnOffScreens#readme) ·
  [README.es.md](https://github.com/pabeernosmatao/OnOffScreens/blob/main/README.es.md).
