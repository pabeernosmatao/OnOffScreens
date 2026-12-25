# OnOffScreens

[English](README.md) · **Español** · [Historial de cambios](CHANGELOG.md)

[![Versión](https://img.shields.io/badge/versi%C3%B3n-5.1.0-38e1b0)](https://github.com/pabeernosmatao/OnOffScreens/releases)
[![Licencia](https://img.shields.io/badge/licencia-MIT-4aabff)](LICENSE)
[![Plataforma](https://img.shields.io/badge/plataforma-Linux%20x86__64-8ea3b9)](#requisitos)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db)](https://tauri.app)
[![KDE Plasma](https://img.shields.io/badge/KDE%20Plasma-5.27%2B%20%2F%206.x-1d99f3)](https://kde.org/es/plasma-desktop/)
[![Hyprland](https://img.shields.io/badge/Hyprland-0.57%2B-58e1c7)](https://hypr.land/)
[![GNOME](https://img.shields.io/badge/GNOME%20Mutter-51.2-4a86cf)](https://www.gnome.org/)
[![niri](https://img.shields.io/badge/niri-26.04-ff6b9d)](https://github.com/YaLTeR/niri)

> **Proyecto personal — probado en KDE Plasma 6 (Wayland) con cuatro pantallas,
> en Hyprland 0.57 (Wayland, configuración Lua con DMS), en GNOME Shell/Mutter
> 51.2 (Wayland) y en niri 26.04 (Wayland) con cuatro pantallas.** La bandeja se
> ha verificado en KDE Plasma y DMS; en GNOME necesita la extensión AppIndicator.
> Los informes de fallos y los parches son bienvenidos.

**Perfiles de monitores para KDE Plasma, Hyprland, GNOME y niri, desde la ventana o la bandeja del sistema.**

OnOffScreens es una pequeña aplicación **Rust + Tauri 2** distribuida como
**AppImage**. Detecta tus monitores, muestra su distribución real y los enciende o
apaga por grupos («perfiles») para cambiar entre los perfiles que tengas creados
con un clic, sin desenchufar cables.

![Ventana principal de OnOffScreens](docs/onoffscreens-ventana.png)

*Pestaña Perfiles: pantallas detectadas, perfiles con sus entornos compatibles y el interruptor para mantener el último perfil entre entornos.*

---

## Novedades de la versión 5.1

- **Soporte para GNOME y niri** además de KDE Plasma e Hyprland. El escritorio se
  detecta en tiempo de ejecución (y se puede forzar con
  `ONOFFSCREENS_BACKEND=gnome` o `ONOFFSCREENS_BACKEND=niri`), así que la misma
  AppImage funciona en los cuatro escritorios.
- **Backend GNOME/Mutter mediante D-Bus.** OnOffScreens habla directamente con
  `org.gnome.Mutter.DisplayConfig` (`GetCurrentState` y
  `ApplyMonitorsConfig`); no hace falta ningún ayudante ni extensión del shell.
- **Distribución persistente en GNOME.** Los perfiles se aplican en modo
  persistente de Mutter, así que GNOME restaura las pantallas y posiciones
  elegidas tras cerrar y volver a iniciar sesión. No se necesita vigilar el
  arranque ni editar archivos de configuración.
- **Perfiles y ajustes de monitores estables en GNOME.** Los perfiles usan el hash
  MD5 del EDID del monitor (normalizando los nombres DRM `HDMI-A-*` al `HDMI-*` de
  Mutter). El modo, la escala, la rotación, el modo de color y el rango RGB se
  guardan en `~/.local/state/onoffscreens/gnome.json` para que una pantalla
  desactivada vuelva con los mismos ajustes. Se conservan el monitor primario
  actual, el modo de distribución raíz y las propiedades de color del monitor.
- **Detección de cambios innecesarios y verificación.** Aplicar un perfil que ya
  coincide con la distribución actual de GNOME no vuelve a reconfigurar las
  pantallas, y después se consulta a Mutter para verificar el resultado.
- **Backend niri mediante IPC.** OnOffScreens usa solo `niri msg` (`--json outputs`
  y acciones `output …`) y nunca edita `config.kdl` ni archivos generados por la
  shell como `dms/outputs.kdl` de DMS. Por eso funciona con DMS, Waybar, Noctalia
  o cualquier otra shell de niri, y sigue funcionando si reinstalas el sistema
  con otra shell. Los perfiles usan IDs basados en el EDID, los ajustes del
  monitor (modo, escala, rotación y VRR) se guardan en
  `~/.local/state/onoffscreens/niri.json`, y el último perfil se restaura al
  iniciar sesión y tras recargas de configuración (`ConfigLoaded`).
- **Perfiles para uno o varios escritorios.** Al crear o editar un perfil puedes
  marcar cualquier combinación de KDE Plasma, Hyprland, GNOME y niri, así que el
  mismo perfil sirve en varios entornos sin duplicarlo. La ventana, la bandeja y
  la CLI muestran los perfiles habilitados para el escritorio activo; el botón
  **Mostrar ocultos** de la ventana enseña los perfiles que no están habilitados
  para el escritorio actual para poder aplicarlos también ahí. Aplicar un perfil
  oculto además lo habilita para ese escritorio. Los perfiles antiguos de un solo
  escritorio se migran automáticamente por su nombre o por sus identificadores
  de monitor.
- **Último perfil compartido o por separado.** Un interruptor en la pantalla
  principal de Perfiles controla **Mantener el último perfil entre entornos**.
  Cuando está activado (por defecto), al iniciar sesión se restaura el último
  perfil aplicado en cualquier escritorio, aunque se eligiera desde otro entorno.
  Si se desactiva, cada escritorio recuerda su propio último perfil aplicado.
- **Configuración de pantallas según el escritorio:** GNOME abre
  `gnome-control-center display` y niri abre su `config.kdl` activo.
- **Se mantiene el comportamiento de KDE Plasma e Hyprland**, mientras que la
  interfaz, la bandeja, las notificaciones y la CLI incluyen ahora textos de GNOME
  y niri en español, catalán e inglés.

## Qué hace la AppImage

- **Detecta el escritorio en tiempo de ejecución** y se comunica con KScreen de
  KDE (`kscreen-doctor`), con Hyprland (`hyprctl`), con la interfaz D-Bus
  `DisplayConfig` de GNOME/Mutter o con niri (`niri msg`).
- **Detecta las pantallas conectadas** y su posición y tamaño reales, y dibuja un
  mapa numerado para saber de un vistazo qué monitor es cuál.
- **Guarda los perfiles por un identificador estable del monitor** (UUID en KDE,
  hash del EDID en Hyprland, GNOME y niri), no por puerto ni por nombre, así que
  un perfil sigue funcionando si cambias un cable o reinstalas el sistema.
- **Cada perfil funciona en los escritorios que elijas.** Los perfiles se guardan
  en el mismo archivo con los escritorios compatibles (KDE Plasma, Hyprland,
  GNOME y/o niri). La ventana, la bandeja y la CLI muestran los habilitados para
  el escritorio activo, y **Mostrar ocultos** permite ver y aplicar los demás
  desde ahí.
- **Enciende y apaga pantallas por perfil.** Las que no están seleccionadas se
  apagan y las que quedan se recolocan sin huecos, manteniendo las filas.
- **Ventana, bandeja nativa del sistema y CLI** para los mismos perfiles. Al hacer
  clic en el icono de la bandeja con el botón izquierdo o derecho se abre el menú,
  que marca el último perfil aplicado y permite aplicar cualquier otro.
- **Arranque automático con la sesión**, empezando oculta en la bandeja si quieres.
  En KDE y GNOME OnOffScreens vuelve a aplicar el último perfil seleccionado tras
  iniciar sesión; en Hyprland y niri lo restaura aunque haya recargas de
  configuración al arrancar.
- Acción **Reconfigurar pantallas** para recuperar la imagen cuando el compositor
  arranca con colores raros o una imagen extraña tras iniciar sesión.
- **Configuración de pantallas según el escritorio:** la configuración KScreen de
  Plasma en KDE, `nwg-displays` o el archivo activo de Hyprland en Hyprland,
  `gnome-control-center display` en GNOME y el `config.kdl` activo en niri.
- **Español, catalán e inglés**, automático o seleccionable.
- **AppImage de un solo archivo:** sin instalación y sin root. Los perfiles y
  ajustes se guardan en tu carpeta personal.
- **Sin telemetría, sin cuentas y sin acceso a la red.**

> OnOffScreens **no** ofrece controles para resolución, frecuencia, escala,
> rotación ni HDR. Solo enciende/apaga salidas y las mueve. En KDE, Plasma
> conserva la configuración de pantallas; en Hyprland se guardan automáticamente
> los ajustes actuales de cada monitor (modo, escala, rotación, VRR, profundidad
> de color y color) para volver a encenderlo igual; en GNOME se guardan el modo,
> la escala, la rotación, el modo de color y el rango RGB con el mismo fin; en
> niri se guardan el modo, la escala, la rotación y el VRR.

## Escritorios compatibles

OnOffScreens detecta la sesión activa automáticamente (`XDG_CURRENT_DESKTOP`,
`HYPRLAND_INSTANCE_SIGNATURE`, `NIRI_SOCKET`, `KDE_FULL_SESSION`,
`GNOME_DESKTOP_SESSION_ID`, `DESKTOP_SESSION`, `XDG_SESSION_DESKTOP` y las
herramientas disponibles). Puedes forzar el backend con
`ONOFFSCREENS_BACKEND=kde`, `ONOFFSCREENS_BACKEND=hyprland`,
`ONOFFSCREENS_BACKEND=gnome` o `ONOFFSCREENS_BACKEND=niri`.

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
- **GNOME con Mutter** (Wayland o X11) mediante la interfaz D-Bus
  `org.gnome.Mutter.DisplayConfig`. Probado en GNOME Shell/Mutter 51.2 (Wayland).
  No hacen falta paquetes extra ni extensiones del shell para los perfiles. Los
  perfiles usan IDs basados en el EDID, Mutter conserva la distribución elegida
  entre sesiones y los ajustes del monitor (modo, escala, rotación, modo de color
  y rango RGB) se guardan en `gnome.json` para volver a encender una pantalla
  desactivada igual que estaba.
- **niri** (probado en niri 26.04, Wayland) mediante la IPC `niri msg`. Los
  perfiles se aplican en vivo con `niri msg output` en vez de editar `config.kdl`
  o archivos de shell como `dms/outputs.kdl` de DMS, así que la integración es
  independiente de la shell y sobrevive a reinstalar el sistema con otra shell.
  Los perfiles usan IDs basados en el EDID, los ajustes del monitor se guardan en
  `niri.json` y, con el arranque automático, el último perfil se restaura tras
  iniciar sesión y tras recargas de configuración de niri.

En XFCE, sway y escritorios similares la ventana se abre, pero no hay backend de
pantallas: no puede detectar ni aplicar perfiles. No está disponible para Windows
ni macOS.

El icono de la bandeja es un **StatusNotifierItem** nativo (la pila de la bandeja
va integrada en la aplicación; no hace falta ninguna librería AppIndicator) y
anuncia `ItemIsMenu = true`, así que las bandejas compatibles abren el mismo menú
con el botón izquierdo o derecho. Plasma lo soporta de forma nativa; en Hyprland
necesitas una bandeja compatible con StatusNotifierItem (DMS funciona tal cual;
Waybar u otro panel de shell con soporte de bandeja también). En GNOME necesitas
un anfitrión compatible como la extensión AppIndicator; en niri necesitas un panel
con soporte de StatusNotifierItem (como DMS, Waybar o Noctalia), y en otros
escritorios también una bandeja compatible.

## Capturas

### Crear y editar perfiles

![Nuevo perfil](docs/onoffscreens-perfiles.png)

*Elige las pantallas que quieres encender y marca en qué entornos debe funcionar el perfil (KDE Plasma, Hyprland, GNOME y/o niri).*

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
chmod +x OnOffScreens_5.1.0_amd64-full.AppImage
./OnOffScreens_5.1.0_amd64-full.AppImage
```

Se publican dos versiones, ambas **x86_64**:

| Versión | Tamaño | Librerías | Recomendada para |
|---|---|---|---|
| `OnOffScreens_5.1.0_amd64-full.AppImage` | ~112 MB | Incluye GTK y WebKitGTK; bandeja integrada | Cualquier distro; la opción segura |
| `OnOffScreens_5.1.0_amd64-portable.AppImage` | ~3,5 MB | Usa GTK/WebKitGTK del sistema; bandeja integrada | Arch/CachyOS y sistemas actualizados |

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
./OnOffScreens_5.1.0_amd64-full.AppImage --appimage-extract-and-run
```

AppImageLauncher, Gearlever y herramientas similares son opcionales; solo integran
la AppImage en el menú de aplicaciones.

Verifica la descarga:

```bash
sha256sum -c OnOffScreens_5.1.0_amd64-full.AppImage.sha256
```

## Requisitos

| Qué | Para qué |
|---|---|
| **KDE Plasma 5.27+ / 6.x** con `kscreen`, **Hyprland** con `hyprctl`, **GNOME** con Mutter o **niri** con `niri msg` | Detectar y aplicar perfiles |
| Linux **x86_64**, glibc 2.35+ | Ejecutar las AppImages oficiales |
| `webkit2gtk-4.1` y `gtk3` | Solo la versión portable |
| Bandeja compatible con StatusNotifierItem | El icono de la bandeja (nativo en Plasma; panel del shell en Hyprland y niri, p. ej. DMS; extensión AppIndicator en GNOME) |
| `gnome-control-center` (GNOME) | Abrir la configuración de pantallas de GNOME desde la app |
| `notify-send` (opcional) | Avisos de escritorio |

No hace falta root para ejecutar OnOffScreens.

## Cómo se usa

### Ventana

1. **Perfiles** muestra las pantallas detectadas, su distribución y los perfiles
   del escritorio activo.
2. **Nuevo perfil** abre el editor; selecciona las pantallas que quieres encender,
   marca los entornos donde debe aparecer el perfil (KDE Plasma, Hyprland, GNOME
   y/o niri), ponle nombre y guarda.
3. Cada perfil tiene **Aplicar**, **Editar** y **Borrar**. El activo queda
   resaltado con la insignia **Activo**. Cada tarjeta indica en qué entornos está
   habilitado.
4. Si hay perfiles no habilitados para el escritorio actual, **Mostrar ocultos**
   los muestra. Al aplicar uno desde ahí también se habilita para este
   escritorio; los identificadores de pantalla se traducen entre UUID de KDE y
   hashes del EDID para que el perfil funcione entre escritorios.
5. El interruptor **Mantener el último perfil entre entornos** decide si el
   último perfil aplicado te acompaña a cualquier escritorio al iniciar sesión o
   si cada escritorio recuerda su último perfil por separado.
6. **Opciones** controla el arranque automático, la bandeja, el idioma,
   reconfigurar pantallas, la numeración, la configuración de pantallas del
   escritorio y la carpeta de configuración. Su tarjeta de datos muestra el
   escritorio detectado y las rutas en uso.

Al aplicar un perfil:
- Se encienden las pantallas del perfil.
- Se apagan las conectadas que no están en él.
- Las que quedan se recolocan sin huecos, manteniendo las filas.

Solo se envían al compositor los cambios que realmente hacen falta. Aplicar un
perfil que ya coincide con la distribución actual no vuelve a reconfigurar las
pantallas. En GNOME, Mutter aplica el perfil de forma persistente, así que se
restaura tras cerrar y volver a iniciar sesión.

### Bandeja del sistema

Haz clic en el icono de la bandeja con el botón izquierdo o derecho para abrir el
menú. Usa el menú nativo StatusNotifierItem y está verificado en KDE Plasma y DMS.
Contiene:

- Los perfiles del escritorio activo, ordenados de más a menos usados
  (alfabéticamente en caso de empate), con el último aplicado marcado.
- **Abrir OnOffScreens**.
- **Pantallas y distribución…**.
- **Reconfigurar pantallas**.
- **Configuración de pantallas de KDE…** / **Configuración de pantallas de
  Hyprland…** / **Configuración de pantallas de GNOME…** / **Configuración de
  pantallas de niri…** (KDE abre el panel de Plasma, Hyprland lanza
  `nwg-displays` si está instalado o abre el archivo de configuración activo de
  Hyprland, GNOME ejecuta `gnome-control-center display` y niri abre su
  `config.kdl` activo).
- **Salir**.

Si el icono de bandeja está activado, cerrar la ventana mantiene OnOffScreens en la
bandeja. Usa **Salir** para terminar.

### Reconfigurar pantallas

Usa **Opciones → Avanzado → Reconfigurar pantallas** (o la entrada de la bandeja)
cuando la imagen o los colores se vean mal tras iniciar sesión. Pide al
compositor que vuelva a aplicar las salidas encendidas actuales (`kscreen-doctor`
en KDE, `hyprctl` + `forcerendererreload` en Hyprland, un `ApplyMonitorsConfig`
persistente a través de Mutter en GNOME y `niri msg output` en niri). La pantalla
puede parpadear un momento; no cambia tu perfil activo.

Es la forma más rápida de recuperarse cuando KDE, Hyprland, GNOME o niri arranca
con una configuración HDR/alta frecuencia que no se aplicó bien. Si ocurre en cada
inicio, baja la frecuencia o desactiva HDR para esas salidas en la configuración
de pantallas del escritorio.

### Arrancar con la sesión

Activa **Iniciar con el sistema** en *Opciones*. Se crea la entrada
`~/.config/autostart/onoffscreens.desktop` apuntando a la AppImage actual. Si mueves
la AppImage, ábrela una vez y la ruta se actualiza sola.

Con arranque automático y bandeja activados, la app se inicia oculta y solo
aparece el icono. Mientras siga en la bandeja no se consultan las pantallas; el
estado se lee al abrir la ventana o al ejecutar una acción.

En KDE y GNOME, el escritorio guarda su propia distribución, pero si el último
perfil se eligió en otro entorno (con **Mantener el último perfil entre
entornos** activado), OnOffScreens lo vuelve a aplicar poco después de iniciar
sesión cuando el arranque automático está activado. Con el interruptor
desactivado, cada escritorio restaura su propio último perfil por separado.

En Hyprland y niri, los cambios de monitores aplicados en tiempo de ejecución solo
los mantiene el compositor en marcha: al cerrar sesión o recargar la configuración
se vuelve a las reglas de la configuración. Con el arranque automático activado,
OnOffScreens vuelve a aplicar el último perfil poco después de iniciar sesión y
después escucha los eventos del compositor durante unos 30 segundos (el socket de
eventos de Hyprland o el evento `ConfigLoaded` de `niri msg --json event-stream`).
Cuando una shell recarga la configuración al arrancar (por ejemplo, cuando DMS
regenera su layout), OnOffScreens espera a que termine la recarga y vuelve a aplicar
el perfil, para conservar pantallas y distribución en la siguiente sesión. Tras un
`hyprctl reload` o `niri msg action load-config-file` manual más tarde, aplica un
perfil otra vez (o ejecuta `--apply`) para recuperarlo.

### CLI

```bash
./OnOffScreens_5.1.0_amd64-full.AppImage                 # abre la ventana
./OnOffScreens_5.1.0_amd64-full.AppImage --tray          # inicia solo en la bandeja
./OnOffScreens_5.1.0_amd64-full.AppImage --list          # lista perfiles del escritorio activo
./OnOffScreens_5.1.0_amd64-full.AppImage --apply "Trabajo"  # aplica por nombre
./OnOffScreens_5.1.0_amd64-full.AppImage --apply 2       # aplica por índice
./OnOffScreens_5.1.0_amd64-full.AppImage --status        # pantallas detectadas
./OnOffScreens_5.1.0_amd64-full.AppImage --renumber      # recalcula la numeración
./OnOffScreens_5.1.0_amd64-full.AppImage --help          # ayuda
./OnOffScreens_5.1.0_amd64-full.AppImage --version       # versión de la app
```

`ONOFFSCREENS_BACKEND` y `ONOFFSCREENS_IDIOMA` también funcionan en las llamadas
por CLI.

## Perfiles y datos

Los perfiles se guardan por un **identificador estable del monitor** (el UUID de
KDE o, en Hyprland, GNOME y niri, el hash MD5 del EDID), así que el mismo perfil
funciona aunque cambies un monitor de puerto o de compositor. Cada perfil guarda
la lista de entornos en los que está habilitado (`backends`); los perfiles de
versiones anteriores con un único campo `backend` o sin campo de escritorio se
migran automáticamente por su nombre (`niri`, `gnome`, `hypr`, `kde`/`plasma`) o
por el formato de sus identificadores (UUID de KDE o hash del EDID de
Hyprland/GNOME/niri). Los perfiles no habilitados para el escritorio activo se
ocultan por defecto y se pueden mostrar o aplicar desde la ventana (o por nombre
con `--apply`); al aplicar uno se habilita también para el escritorio actual.
Cuando se aplica en otro escritorio un perfil creado en uno, sus identificadores
de pantalla se traducen mediante el hash del EDID, el nombre de conector guardado
en `mapa.json` y `/sys/class/drm`, para que los UUID de KScreen de KDE y los IDs
basados en EDID correspondan a los mismos monitores físicos. La última selección
se guarda globalmente en `lastProfile`, mientras que cada escritorio mantiene su
propia entrada en `lastProfiles`; el ajuste `shareLastProfile` decide si el último
perfil se comparte entre entornos o se recuerda por separado en cada uno. En Hyprland también
se guardan los ajustes actuales de cada monitor (modo, escala, rotación, VRR,
profundidad de color y configuración de color/SDR); en GNOME se guardan el modo, la
escala, la rotación, el modo de color y el rango RGB; en niri se guardan el modo,
la escala, la rotación y el VRR. Así, una pantalla desactivada vuelve con los
mismos ajustes. Las pantallas nuevas reciben el siguiente número libre por
posición y los números sobreviven a los reinicios.

**Reasignar numeración** recalcula los números según la distribución actual.
Enciende todas las pantallas antes de usarlo.

| Qué | Dónde |
|---|---|
| Perfiles | `~/.config/onoffscreens/perfiles.json` |
| Ajustes | `~/.config/onoffscreens/config.json` |
| Mapa de pantallas | `~/.local/state/onoffscreens/mapa.json` |
| Ajustes guardados de monitores de Hyprland | `~/.local/state/onoffscreens/hyprland.json` |
| Ajustes guardados de monitores de GNOME | `~/.local/state/onoffscreens/gnome.json` |
| Ajustes guardados de monitores de niri | `~/.local/state/onoffscreens/niri.json` |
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
ONOFFSCREENS_IDIOMA=ca ./OnOffScreens_5.1.0_amd64-full.AppImage
```

## Problemas típicos

- **No veo el icono de bandeja:** en Plasma los iconos nuevos aparecen en la zona
  oculta (`^`). Clic derecho en la bandeja → *Configurar bandeja del sistema…* →
  *Entradas* → *OnOffScreens* → *Siempre visible*. En Hyprland comprueba que tu
  panel tiene una bandeja StatusNotifierItem (DMS funciona tal cual). En GNOME
  activa la extensión AppIndicator.
- **El clic izquierdo no abre el menú de la bandeja en un panel personalizado:**
  OnOffScreens anuncia `ItemIsMenu = true` para que las bandejas compatibles abran
  el menú con cualquiera de los dos botones; con el botón derecho siempre se abre.
  KDE Plasma y DMS están verificados.
- **«No se pudieron detectar las pantallas»:** en KDE instala `kscreen` y comprueba
  que `kscreen-doctor -j` funciona en tu sesión Plasma; en Hyprland comprueba que
  `hyprctl -j monitors all` funciona dentro de la sesión; en GNOME comprueba que
  estás en una sesión GNOME/Mutter y que el bus de sesión expone
  `org.gnome.Mutter.DisplayConfig`. También puedes forzar el backend con
  `ONOFFSCREENS_BACKEND=kde`, `ONOFFSCREENS_BACKEND=hyprland` o
  `ONOFFSCREENS_BACKEND=gnome`.
- **No se abre la configuración de pantallas de GNOME:** instala
  `gnome-control-center` (paquete `gnome-control-center` en la mayoría de
  distribuciones).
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
src-tauri/            backend Rust (detección de escritorio, KDE/Hyprland/GNOME/niri, perfiles, bandeja, autostart)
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
`kscreen-doctor -j`; en Hyprland, `hyprctl version` y `hyprctl -j monitors all`;
en niri, `niri --version` y `niri msg --json outputs` cuando informes de un
problema de pantallas.

## Licencia

OnOffScreens usa la licencia **MIT** — ver [LICENSE](LICENSE).
