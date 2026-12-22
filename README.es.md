# OnOffScreens

[English](README.md) · **Español** · [Historial de cambios](CHANGELOG.md)

[![Versión](https://img.shields.io/badge/versi%C3%B3n-3.0.0-38e1b0)](https://github.com/pabeernosmatao/OnOffScreens/releases)
[![Licencia](https://img.shields.io/badge/licencia-MIT-4aabff)](LICENSE)
[![Plataforma](https://img.shields.io/badge/plataforma-Linux%20x86__64-8ea3b9)](#requisitos)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db)](https://tauri.app)
[![KDE Plasma](https://img.shields.io/badge/KDE%20Plasma-5.27%2B%20%2F%206.x-1d99f3)](https://kde.org/es/plasma-desktop/)
[![Hyprland](https://img.shields.io/badge/Hyprland-0.57%2B-58e1c7)](https://hypr.land/)

> **Proyecto personal — probado en KDE Plasma 6 (Wayland) con cuatro pantallas y
> en Hyprland 0.57 (Wayland, configuración Lua con DMS).** La bandeja se ha
> verificado tanto en KDE Plasma como en DMS. Los informes de fallos y los parches
> son bienvenidos.

**Perfiles de monitores para KDE Plasma y Hyprland, desde la ventana o la bandeja del sistema.**

OnOffScreens es una pequeña aplicación **Rust + Tauri 2** distribuida como
**AppImage**. Detecta tus monitores, muestra su distribución real y los enciende o
apaga por grupos («perfiles») para cambiar entre los perfiles que tengas creados
con un clic, sin desenchufar cables.

![Ventana principal de OnOffScreens](docs/onoffscreens-ventana.png)

*Pestaña Perfiles: pantallas detectadas, perfiles guardados y el activo resaltado.*

---

## Novedades de la versión 3.0

- **Soporte para Hyprland** además de KDE Plasma. El escritorio se detecta en
  tiempo de ejecución (y se puede forzar con `ONOFFSCREENS_BACKEND=kde` o
  `ONOFFSCREENS_BACKEND=hyprland`), así que la misma AppImage funciona en ambos
  escritorios.
- **Reglas de Hyprland en vivo sin tocar archivos de configuración.** Usa
  `hl.monitor` en Hyprland 0.57+ con la API de configuración Lua, o
  `hyprctl keyword monitor` con el parser clásico de Hyprlang. Funciona con
  cualquier shell o distribución de archivos (incluido DMS) y nunca pisa archivos
  generados automáticamente.
- **Perfiles y ajustes de monitores estables en Hyprland.** Los perfiles usan el
  hash MD5 del EDID y selectores `desc:` cuando no son ambiguos. El modo, la
  escala, la rotación, VRR, la profundidad de color y los ajustes de color/SDR de
  cada salida se guardan automáticamente en
  `~/.local/state/onoffscreens/hyprland.json` y se restauran al volver a encenderla.
- **Arranque automático que sobrevive a las recargas de inicio.** Al iniciar
  sesión, OnOffScreens vuelve a aplicar el último perfil y después escucha el socket
  de eventos de Hyprland durante unos 30 segundos, reaplicándolo tras las recargas
  de configuración (con un pequeño retardo) para que shells como DMS no borren la
  configuración restaurada al regenerar su layout.
- **Menú de bandeja nativo que se abre con clic izquierdo o derecho.** La bandeja
  está implementada directamente sobre StatusNotifierItem y anuncia
  `ItemIsMenu = true`; no necesita la librería `libayatana-appindicator`.
  Verificada en KDE Plasma y DMS.
- **Configuración de pantallas según el escritorio:** en KDE abre la configuración
  de pantallas de Plasma; en Hyprland abre `nwg-displays` si está instalado o, si
  no, el archivo de configuración activo de Hyprland.
- **Se mantiene el comportamiento de KDE Plasma**, mientras que la interfaz, las
  notificaciones, la bandeja y la CLI muestran el escritorio detectado e incluyen
  textos específicos de Hyprland en español, catalán e inglés.

## Qué hace la AppImage

- **Detecta el escritorio en tiempo de ejecución** y se comunica con KScreen de
  KDE (`kscreen-doctor`) o con Hyprland (`hyprctl`).
- **Detecta las pantallas conectadas** y su posición y tamaño reales, y dibuja un
  mapa numerado para saber de un vistazo qué monitor es cuál.
- **Guarda los perfiles por un identificador estable del monitor** (UUID en KDE,
  hash del EDID en Hyprland), no por puerto ni por nombre, así que un perfil sigue
  funcionando si cambias un cable o reinstalas el sistema.
- **Enciende y apaga pantallas por perfil.** Las que no están seleccionadas se
  apagan y las que quedan se recolocan sin huecos, manteniendo las filas.
- **Ventana, bandeja nativa del sistema y CLI** para los mismos perfiles. Al hacer
  clic en el icono de la bandeja con el botón izquierdo o derecho se abre el menú,
  que marca el último perfil aplicado y permite aplicar cualquier otro.
- **Arranque automático con la sesión**, empezando oculta en la bandeja si quieres.
  En Hyprland restaura el último perfil tras iniciar sesión, incluidas las recargas
  de configuración que hacen las shells mientras arranca la sesión.
- Acción **Reconfigurar pantallas** para recuperar la imagen cuando el compositor
  arranca con colores raros o una imagen extraña tras iniciar sesión.
- **Configuración de pantallas según el escritorio:** la configuración KScreen de
  Plasma en KDE, o `nwg-displays` / el archivo activo de Hyprland en Hyprland.
- **Español, catalán e inglés**, automático o seleccionable.
- **AppImage de un solo archivo:** sin instalación y sin root. Los perfiles y
  ajustes se guardan en tu carpeta personal.
- **Sin telemetría, sin cuentas y sin acceso a la red.**

> OnOffScreens **no** ofrece controles para resolución, frecuencia, escala,
> rotación ni HDR. Solo enciende/apaga salidas y las mueve. En KDE, Plasma
> conserva la configuración de pantallas; en Hyprland se guardan automáticamente
> los ajustes actuales de cada monitor (modo, escala, rotación, VRR, profundidad
> de color y color) para volver a encenderlo igual.

## Escritorios compatibles

OnOffScreens detecta la sesión activa automáticamente (`XDG_CURRENT_DESKTOP`,
`HYPRLAND_INSTANCE_SIGNATURE`, `KDE_FULL_SESSION`, `DESKTOP_SESSION` y las
herramientas disponibles). Puedes forzar el backend con `ONOFFSCREENS_BACKEND=kde`
o `ONOFFSCREENS_BACKEND=hyprland`.

- **KDE Plasma 5.27+ o 6.x** (Wayland o X11) con `kscreen-doctor`, del paquete
  `kscreen`.
- **Hyprland** con `hyprctl` (tanto el parser clásico de Hyprlang como la API de
  configuración Lua de Hyprland 0.57+). Las reglas se aplican en vivo mediante la
  IPC de Hyprland en vez de editar un archivo de configuración, así que funcionan
  con cualquier shell o distribución de archivos —incluidos DMS u otras
  configuraciones que guardan su Lua fuera de `~/.config/hypr`. Los perfiles usan
  IDs basados en el EDID y selectores de monitor `desc:` cuando no son ambiguos,
  para seguir funcionando si cambias de puerto. Los ajustes de cada monitor se
  guardan automáticamente y se restauran al volver a encender una salida.

En GNOME, XFCE, sway, niri y escritorios similares la ventana se abre, pero no hay
backend de pantallas: no puede detectar ni aplicar perfiles. No está disponible
para Windows ni macOS.

El icono de la bandeja es un **StatusNotifierItem** nativo (la pila de la bandeja
va integrada en la aplicación; no hace falta ninguna librería AppIndicator) y
anuncia `ItemIsMenu = true`, así que las bandejas compatibles abren el mismo menú
con el botón izquierdo o derecho. Plasma lo soporta de forma nativa; en Hyprland
necesitas una bandeja compatible con StatusNotifierItem (DMS funciona tal cual;
Waybar u otro panel de shell con soporte de bandeja también). En otros escritorios
necesitas una bandeja compatible (por ejemplo, GNOME con la extensión
AppIndicator).

## Capturas

### Crear y editar perfiles

![Nuevo perfil](docs/onoffscreens-perfiles.png)

*Elige las pantallas que quieres encender pulsando el mapa o la lista.*

### Opciones

![Opciones](docs/onoffscreens-opciones.png)

*Arranque automático, bandeja, idioma, reconfigurar pantallas y acciones avanzadas.*

### Bandeja del sistema

<img src="docs/onoffscreens-iconos.png" alt="Menú de la bandeja de OnOffScreens" width="300">

*La bandeja deja todos los perfiles a un clic, incluida la acción de recuperación.*

## Descargar y ejecutar

Descarga la última AppImage desde
[Releases](https://github.com/pabeernosmatao/OnOffScreens/releases/latest), dale
permisos de ejecución y arráncala:

```bash
chmod +x OnOffScreens_3.0.0_amd64-full.AppImage
./OnOffScreens_3.0.0_amd64-full.AppImage
```

Se publican dos versiones, ambas **x86_64**:

| Versión | Tamaño | Librerías | Recomendada para |
|---|---|---|---|
| `OnOffScreens_3.0.0_amd64-full.AppImage` | ~100 MB | Incluye GTK y WebKitGTK; bandeja integrada | Cualquier distro; la opción segura |
| `OnOffScreens_3.0.0_amd64-portable.AppImage` | ~3,5 MB | Usa GTK/WebKitGTK del sistema; bandeja integrada | Arch/CachyOS y sistemas actualizados |

Las releases oficiales se compilan en **Ubuntu 22.04**, así que necesitan como
máximo **glibc 2.35**. Si compilas las AppImages localmente en una distro más
nueva, pueden no arrancar en sistemas más antiguos.

La portable necesita `webkit2gtk-4.1` y `gtk3`:

```bash
# Arch / CachyOS
sudo pacman -S webkit2gtk-4.1 gtk3

# Ubuntu / Debian
sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0

# Fedora
sudo dnf install webkit2gtk4.1 gtk3
```

Si tu sistema no tiene FUSE2 (Ubuntu 24.04 por defecto):

```bash
sudo apt install libfuse2t64
# o
./OnOffScreens_3.0.0_amd64-full.AppImage --appimage-extract-and-run
```

AppImageLauncher, Gearlever y herramientas similares son opcionales; solo integran
la AppImage en el menú de aplicaciones.

Verifica la descarga:

```bash
sha256sum -c OnOffScreens_3.0.0_amd64-full.AppImage.sha256
```

## Requisitos

| Qué | Para qué |
|---|---|
| **KDE Plasma 5.27+ / 6.x** con `kscreen` **o Hyprland** con `hyprctl` | Detectar y aplicar perfiles |
| Linux **x86_64**, glibc 2.35+ | Ejecutar las AppImages oficiales |
| `webkit2gtk-4.1` y `gtk3` | Solo la versión portable |
| Bandeja compatible con StatusNotifierItem | El icono de la bandeja (nativo en Plasma; panel del shell en Hyprland, p. ej. DMS) |
| `notify-send` (opcional) | Avisos de escritorio |

No hace falta root para ejecutar OnOffScreens.

## Cómo se usa

### Ventana

1. **Perfiles** muestra las pantallas detectadas, su distribución y tus perfiles.
2. **Nuevo perfil** abre el editor; selecciona las pantallas que quieres encender,
   ponle nombre y guarda.
3. Cada perfil tiene **Aplicar**, **Editar** y **Borrar**. El activo queda
   resaltado con la insignia **Activo**.
4. **Opciones** controla el arranque automático, la bandeja, el idioma,
   reconfigurar pantallas, la numeración, la configuración de pantallas del
   escritorio y la carpeta de configuración. Su tarjeta de datos muestra el
   escritorio detectado y las rutas en uso.

Al aplicar un perfil:
- Se encienden las pantallas del perfil.
- Se apagan las conectadas que no están en él.
- Las que quedan se recolocan sin huecos, manteniendo las filas.

Solo se envían al compositor los cambios que realmente hacen falta. Aplicar un
perfil que ya coincide con la distribución actual no vuelve a reconfigurar las
pantallas.

### Bandeja del sistema

Haz clic en el icono de la bandeja con el botón izquierdo o derecho para abrir el
menú. Usa el menú nativo StatusNotifierItem y está verificado en KDE Plasma y DMS.
Contiene:

- Tus perfiles, con el último aplicado marcado.
- **Abrir OnOffScreens**.
- **Pantallas y distribución…**.
- **Reconfigurar pantallas**.
- **Configuración de pantallas de KDE…** / **Configuración de pantallas de
  Hyprland…** (abre `nwg-displays` si está instalado; si no, el archivo de
  configuración activo de Hyprland).
- **Salir**.

Si el icono de bandeja está activado, cerrar la ventana mantiene OnOffScreens en la
bandeja. Usa **Salir** para terminar.

### Reconfigurar pantallas

Usa **Opciones → Avanzado → Reconfigurar pantallas** (o la entrada de la bandeja)
cuando la imagen o los colores se vean mal tras iniciar sesión. Pide al
compositor que vuelva a aplicar las salidas encendidas actuales (`kscreen-doctor`
en KDE, `hyprctl` + `forcerendererreload` en Hyprland). La pantalla puede
parpadear un momento; no cambia tu perfil activo.

Es la forma más rápida de recuperarse cuando KDE o Hyprland arranca con una
configuración HDR/alta frecuencia que no se aplicó bien. Si ocurre en cada inicio,
baja la frecuencia o desactiva HDR para esas salidas en la configuración de
pantallas del escritorio.

### Arrancar con la sesión

Activa **Iniciar con el sistema** en *Opciones*. Se crea la entrada
`~/.config/autostart/onoffscreens.desktop` apuntando a la AppImage actual. Si mueves
la AppImage, ábrela una vez y la ruta se actualiza sola.

Con arranque automático y bandeja activados, la app se inicia oculta y solo
aparece el icono. Mientras siga en la bandeja no se consultan las pantallas; el
estado se lee al abrir la ventana o al ejecutar una acción.

En Hyprland, las reglas de monitores aplicadas en tiempo de ejecución solo las
mantiene el compositor en marcha: al cerrar sesión o ejecutar `hyprctl reload` se
vuelve a las reglas de la configuración de Hyprland. Con el arranque automático
activado, OnOffScreens vuelve a aplicar el último perfil poco después de iniciar
sesión y después escucha el socket de eventos de Hyprland durante unos 30 segundos.
Cuando una shell recarga la configuración al arrancar (por ejemplo, cuando DMS
regenera su layout), OnOffScreens espera a que termine la recarga y vuelve a aplicar
el perfil, para conservar pantallas y distribución en la siguiente sesión. Tras un
`hyprctl reload` manual más tarde, aplica un perfil otra vez (o ejecuta `--apply`)
para recuperarlo.

### CLI

```bash
./OnOffScreens_3.0.0_amd64-full.AppImage                 # abre la ventana
./OnOffScreens_3.0.0_amd64-full.AppImage --tray          # inicia solo en la bandeja
./OnOffScreens_3.0.0_amd64-full.AppImage --list          # lista perfiles
./OnOffScreens_3.0.0_amd64-full.AppImage --apply "Trabajo"  # aplica por nombre
./OnOffScreens_3.0.0_amd64-full.AppImage --apply 2       # aplica por índice
./OnOffScreens_3.0.0_amd64-full.AppImage --status        # pantallas detectadas
./OnOffScreens_3.0.0_amd64-full.AppImage --renumber      # recalcula la numeración
./OnOffScreens_3.0.0_amd64-full.AppImage --help          # ayuda
./OnOffScreens_3.0.0_amd64-full.AppImage --version       # versión de la app
```

`ONOFFSCREENS_BACKEND` y `ONOFFSCREENS_IDIOMA` también funcionan en las llamadas
por CLI.

## Perfiles y datos

Los perfiles se guardan por un **identificador estable del monitor** (el UUID de
KDE o, en Hyprland, el hash MD5 del EDID), así que el mismo perfil funciona aunque
cambies un monitor de puerto. En Hyprland también se guardan los ajustes actuales de
cada monitor para que una pantalla desactivada vuelva con el mismo modo, escala,
rotación, VRR, profundidad de color y configuración de color/SDR. Las pantallas
nuevas reciben el siguiente número libre por posición y los números sobreviven a los
reinicios.

**Reasignar numeración** recalcula los números según la distribución actual.
Enciende todas las pantallas antes de usarlo.

| Qué | Dónde |
|---|---|
| Perfiles | `~/.config/onoffscreens/perfiles.json` |
| Ajustes | `~/.config/onoffscreens/config.json` |
| Mapa de pantallas | `~/.local/state/onoffscreens/mapa.json` |
| Ajustes guardados de monitores de Hyprland | `~/.local/state/onoffscreens/hyprland.json` |
| Autostart | `~/.config/autostart/onoffscreens.desktop` |

Si usabas la versión antigua en Python (o el nombre anterior `pantallas`), sus
datos se migran en el primer arranque y los archivos originales no se borran.

## Idiomas

La interfaz está disponible en **español, catalán e inglés**.

- **Automático** sigue el locale del sistema: las variantes del español (`es_*`)
  usan español, las del catalán (`ca_*`) usan catalán y el resto usa inglés.
- Puedes forzar el idioma en **Opciones → Idioma**.
- Para scripts o pruebas, `ONOFFSCREENS_IDIOMA` sigue teniendo prioridad:

```bash
ONOFFSCREENS_IDIOMA=ca ./OnOffScreens_3.0.0_amd64-full.AppImage
```

## Problemas típicos

- **No veo el icono de bandeja:** en Plasma los iconos nuevos aparecen en la zona
  oculta (`^`). Clic derecho en la bandeja → *Configurar bandeja del sistema…* →
  *Entradas* → *OnOffScreens* → *Siempre visible*. En Hyprland comprueba que tu
  panel tiene una bandeja StatusNotifierItem (DMS funciona tal cual).
- **El clic izquierdo no abre el menú de la bandeja en un panel personalizado:**
  OnOffScreens anuncia `ItemIsMenu = true` para que las bandejas compatibles abran
  el menú con cualquiera de los dos botones; con el botón derecho siempre se abre.
  KDE Plasma y DMS están verificados.
- **«No se pudieron detectar las pantallas»:** en KDE instala `kscreen` y comprueba
  que `kscreen-doctor -j` funciona en tu sesión Plasma; en Hyprland comprueba que
  `hyprctl -j monitors all` funciona dentro de la sesión. También puedes forzar el
  backend con `ONOFFSCREENS_BACKEND=kde` o `ONOFFSCREENS_BACKEND=hyprland`.
- **El perfil de Hyprland se pierde tras `hyprctl reload`:** Hyprland borra las
  reglas de monitores en tiempo de ejecución al recargar o cerrar sesión y las
  relee de su configuración. Aplica un perfil otra vez para recuperarlo; con el
  arranque automático activado, el último perfil también se restaura solo al
  iniciar sesión, incluidas las recargas de configuración que hacen las shells
  como DMS durante los primeros ~30 segundos de la sesión.
- **No se abre la configuración de pantallas de Hyprland:** instala
  `nwg-displays` (opcional) o comprueba que existe el archivo de configuración
  que usa Hyprland (`HYPRLAND_CONFIG`, `--config`, o
  `~/.config/hypr/config/monitors.lua` / `hyprland.lua` / `hyprland.conf`).
- **La AppImage portable no arranca:** instala `webkit2gtk-4.1` y `gtk3`, o usa la
  full. Sin FUSE, ejecútala con `--appimage-extract-and-run`.
- **Los números no cuadran tras cambiar monitores:** enciende todas las pantallas
  y usa *Opciones → Reasignar numeración*.
- **Un perfil no enciende una pantalla:** esa pantalla no está conectada. Los
  perfiles guardan UUIDs, así que vuelve a funcionar al reconectar el monitor.
- **Colores raros o `Modeset failed` en el journal al iniciar sesión:** KDE está
  restaurando una configuración con HDR y/o una frecuencia alta; OnOffScreens no
  cambia modos ni HDR. Usa **Reconfigurar pantallas** para forzar una
  reaplicación. Si se repite, baja la frecuencia o desactiva HDR para esas salidas
  en KDE.
- **KWin se congela al cambiar de perfil:** la versión 2.1 envía solo los cambios
  necesarios en vez de volver a encender todas las pantallas. Si sigue pasando, el
  bloqueo está en KDE/KWin; la acción de recuperación y las líneas del journal de
  la app ayudan a diagnosticarlo.

Fallos y peticiones:
[github.com/pabeernosmatao/OnOffScreens/issues](https://github.com/pabeernosmatao/OnOffScreens/issues).

## Compilar

Requisitos generales: **Node.js 20+**, **Rust** estable y las dependencias de
Tauri 2.

**Arch / CachyOS**

```bash
sudo pacman -S --needed base-devel curl wget file openssl nodejs npm rust \
  webkit2gtk-4.1 gtk3 librsvg
```

**Ubuntu 24.04**

```bash
sudo apt install build-essential curl wget file libssl-dev \
  libwebkit2gtk-4.1-dev librsvg2-dev libxdo-dev patchelf
```

**Fedora**

```bash
sudo dnf install gcc-c++ make curl wget file openssl-devel \
  webkit2gtk4.1-devel librsvg2-devel patchelf
```

Después:

```bash
npm install
npm run tauri dev       # desarrollo
npm run appimage        # genera las AppImages full y portable en release/
```

Para trabajar en la interfaz sin compositor puedes usar el backend simulado (solo
en compilaciones de desarrollo):

```bash
ONOFFSCREENS_MOCK=1 npm run tauri dev
```

`npm run appimage` genera la AppImage full con Tauri y deriva la portable con
[`scripts/package-appimages.sh`](scripts/package-appimages.sh). El
[workflow de GitHub Actions](.github/workflows/build-appimage.yml) compila ambas en
Ubuntu 22.04 y publica una release al empujar un tag `v*`.

### Estructura del proyecto

```text
src/                  interfaz React + TypeScript
src-tauri/            backend Rust (detección de escritorio, KDE/Hyprland, perfiles, bandeja, autostart)
src-tauri/icons/      iconos de app y bandeja (incluidos en el binario)
scripts/              empaquetado de la AppImage portable
release/              notas de release (las AppImages se publican en GitHub Releases)
legacy/               versión Python original + instaladores
docs/                 capturas y documentación
.github/workflows/    compilación de las AppImages
CHANGELOG.md          historial de versiones
```

## Contribuir

Es un proyecto personal, pero los informes de fallos y los pull requests son
bienvenidos. Los issues y PRs pueden escribirse en **inglés o español**. Incluye
tu distro y versión del escritorio; en KDE, `kscreen-doctor --version` y
`kscreen-doctor -j`; en Hyprland, `hyprctl version` y `hyprctl -j monitors all`
cuando informes de un problema de pantallas.

## Licencia

OnOffScreens usa la licencia **MIT** — ver [LICENSE](LICENSE).
