# Changelog

## 5.1.0 — 2026-12-25

### Añadido

- Cada perfil puede habilitarse para uno o varios entornos a la vez (`backends`):
  al crear o editar un perfil se marcan KDE Plasma, Hyprland, GNOME y/o niri. La
  ventana, la bandeja y la CLI muestran los perfiles habilitados para el
  escritorio activo. Los perfiles antiguos con el campo `backend` o sin escritorio
  se migran automáticamente por su nombre (`niri`, `gnome`, `hypr`,
  `kde`/`plasma`) o por sus identificadores de monitor.
- Botón **Mostrar ocultos** en la pestaña Perfiles para ver los perfiles no
  habilitados para el escritorio activo y aplicarlos desde ahí; al aplicarlos se
  habilitan también para ese escritorio (con sufijo de entorno si el nombre ya
  existe). La CLI permite aplicar perfiles ocultos por nombre o identificador.
- Traducción de identificadores de pantalla entre escritorios (UUID de KScreen en
  KDE y hash del EDID en Hyprland, GNOME y niri) mediante EDID, el nombre de
  conector de `mapa.json` y `/sys/class/drm`, permitiendo aplicar un perfil de un
  escritorio en otro.
- Restauración del último perfil seleccionado al iniciar sesión con KDE y GNOME,
  además de Hyprland y niri. El perfil aplicado más recientemente a nivel global
  (`lastProfile`) tiene prioridad sobre el último perfil guardado por escritorio.
- Interruptor **Mantener el último perfil entre entornos** en la pantalla
  principal de Perfiles (activado por defecto, `shareLastProfile` en
  `config.json`). Desactivado, cada escritorio recuerda y restaura su propio
  último perfil por separado.
- Nuevas traducciones en español, catalán e inglés para la selección de entornos,
  los perfiles ocultos y el interruptor de último perfil compartido.

### Cambiado

- Los perfiles pasan del campo único `backend` a la lista `backends`, con
  migración automática y persistente del archivo `perfiles.json`.
- La sección de perfiles muestra los entornos compatibles de cada tarjeta y la
  bandeja/CLI respetan los perfiles habilitados para el escritorio activo.
- Documentación bilingüe y notas de release actualizadas; capturas renovadas.

## 5.0.0 — 2026-12-25

### Añadido

- Soporte para **GNOME** y **niri** además de KDE Plasma e Hyprland. El escritorio
  se detecta automáticamente en tiempo de ejecución y se puede forzar con
  `ONOFFSCREENS_BACKEND=gnome` (también `mutter` o `gnome-shell`) o
  `ONOFFSCREENS_BACKEND=niri`.
- Backend GNOME/Mutter mediante D-Bus (`org.gnome.Mutter.DisplayConfig` en
  `/org/gnome/Mutter/DisplayConfig`): lectura del estado con `GetCurrentState` y
  aplicación persistente con `ApplyMonitorsConfig` (método 2), sin herramientas
  externas ni edición de archivos de configuración.
- Identificadores estables de monitor en GNOME mediante el hash MD5 del EDID en
  `/sys/class/drm`, con normalización de conectores `HDMI-A-*` ↔ `HDMI-*` y
  alternativas por descripción/nombre si no hay EDID.
- Conservación automática de los ajustes de cada monitor GNOME (modo, escala,
  rotación, modo de color y rango RGB) en
  `~/.local/state/onoffscreens/gnome.json`, para volver a encender una pantalla
  desactivada con los mismos ajustes.
- Preservación del monitor primario (o selección determinista si el primario
  actual se apaga), del `layout-mode` raíz y de las propiedades de color y rango
  RGB del monitor al aplicar perfiles GNOME.
- Detección de perfiles que ya coinciden con el estado actual para no reconfigurar
  GNOME de nuevo, y verificación acotada tras aplicar.
- **Reconfigurar pantallas** en GNOME reaplica la configuración actual de forma
  persistente a través de Mutter.
- La configuración de pantallas del escritorio en GNOME abre
  `gnome-control-center display`.
- Backend **niri** mediante su IPC (`niri msg --json outputs`, `niri msg output` y
  `niri msg action load-config-file`), sin editar `config.kdl` ni archivos
  generados por shells como `dms/outputs.kdl`. Funciona con DMS, Waybar, Noctalia
  o cualquier otra shell y sobrevive a reinstalar el sistema con otra shell.
- Identificadores estables de monitor en niri mediante el hash MD5 del EDID en
  `/sys/class/drm`, con alternativas por descripción/nombre si no hay EDID, por lo
  que los perfiles existentes de Hyprland/GNOME siguen coincidiendo.
- Conservación automática de los ajustes de cada monitor niri (modo, escala,
  rotación y VRR) en `~/.local/state/onoffscreens/niri.json`, para volver a
  encender una pantalla desactivada con los mismos ajustes.
- Restauración automática del último perfil en niri al iniciar sesión con el
  arranque automático activado, incluyendo las recargas de configuración de la
  shell (`ConfigLoaded` en `niri msg --json event-stream`).
- **Reconfigurar pantallas** en niri reaplica las salidas encendidas con
  `niri msg output`.
- La configuración de pantallas en niri abre el `config.kdl` activo.
- Nuevas traducciones en español, catalán e inglés para GNOME y niri en la
  interfaz, bandeja, notificaciones, CLI y mensajes de error.
- Dependencia directa de `zbus` 5 para el backend GNOME; versión mínima de Rust
  actualizada a 1.87.

### Cambiado

- La ventana, la bandeja y la CLI muestran solo los perfiles del escritorio
  activo; se pueden tener perfiles con el mismo nombre en escritorios distintos.
- El último perfil aplicado se recuerda por escritorio (`lastProfiles` en
  `config.json`), manteniendo compatibilidad con el antiguo `lastProfile`.
- El menú de la bandeja ordena los perfiles de más a menos usados (con orden
  alfabético en caso de empate). El uso se guarda en `config.json` y se actualiza
  cada vez que se aplica un perfil desde la ventana, la bandeja o la CLI.
- Las fichas de perfiles se muestran en orden alfabético por nombre (con orden
  natural para números y sin distinguir mayúsculas ni acentos), también para los
  perfiles nuevos o renombrados.
- La detección de escritorio reconoce las sesiones GNOME (`XDG_CURRENT_DESKTOP`,
  `DESKTOP_SESSION`, `XDG_SESSION_DESKTOP`, `GNOME_DESKTOP_SESSION_ID` y
  `gnome-shell` como alternativa) y las sesiones niri (`XDG_CURRENT_DESKTOP`,
  `DESKTOP_SESSION`, `XDG_SESSION_DESKTOP`, `NIRI_SOCKET` y `niri` como
  alternativa), conservando la prioridad de Hyprland, niri, KDE y GNOME sobre la
  detección por herramientas.
- Se mantiene el comportamiento de KDE Plasma e Hyprland.
- Documentación bilingüe actualizada para GNOME y niri (README en inglés y
  español, notas de release y CHANGELOG), manteniendo la interfaz y la CLI en
  español, catalán e inglés.

### Notas

- GNOME/Mutter guarda de forma persistente la distribución aplicada, por lo que
  no necesita el vigilante de arranque que usan Hyprland y niri; desde 5.1
  OnOffScreens vuelve a aplicar el último perfil al iniciar sesión con el arranque
  automático para compartirlo entre entornos.
- En niri los cambios de `niri msg output` son temporales: con el arranque
  automático activado se restaura el último perfil al iniciar sesión y tras
  recargas de configuración durante los primeros segundos; una recarga manual
  posterior requiere aplicar un perfil de nuevo o ejecutar `--apply`.
- La bandeja sigue siendo un StatusNotifierItem nativo; en GNOME necesita la
  extensión AppIndicator u otro anfitrión compatible.

## 3.0.0 — 2026-12-22

### Añadido

- Soporte para **Hyprland** además de KDE Plasma. El escritorio se detecta
  automáticamente en tiempo de ejecución y se puede forzar con
  `ONOFFSCREENS_BACKEND=kde` o `ONOFFSCREENS_BACKEND=hyprland`.
- Backend Hyprland mediante `hyprctl`: lectura de monitores (incluidas salidas
  desactivadas), aplicación de reglas en vivo con la API Lua de Hyprland 0.57+
  (`hl.monitor`) o el parser clásico Hyprlang (`hyprctl keyword monitor`).
- Perfiles con identificadores estables basados en el hash MD5 del EDID y
  selectores `desc:` cuando no son ambiguos, para que los perfiles sigan
  funcionando al cambiar un monitor de puerto.
- Conservación automática de los ajustes actuales de cada monitor en Hyprland
  (modo, escala, rotación, VRR, profundidad de color y ajustes SDR/color) al
  apagarlo y volver a encenderlo, guardados en
  `~/.local/state/onoffscreens/hyprland.json`.
- Restauración automática del último perfil al iniciar sesión en Hyprland con el
  arranque automático activado, incluso después de las recargas de configuración
  que hacen las shells (como DMS) al arrancar la sesión.
- Acción de configuración de pantallas adaptada al escritorio: en KDE sigue
  abriendo el panel de Plasma; en Hyprland abre `nwg-displays` si está instalado
  o el archivo de configuración activo de Hyprland.
- La interfaz muestra el escritorio detectado en la pestaña de datos y textos
  específicos de KDE/Hyprland en la interfaz, bandeja, notificaciones y CLI.
- Nuevas traducciones en español, catalán e inglés para Hyprland y escritorios no
  compatibles.

### Cambiado

- El backend KDE se ha separado en su propio módulo dentro de `displays/`; su
  comportamiento funcional se mantiene.
- En Hyprland solo se envían reglas cuando la distribución actual no coincide con
  el perfil, y se verifica el resultado tras aplicar.
- **Reconfigurar pantallas** en Hyprland reaplica las reglas de las salidas
  encendidas y fuerza una recarga del renderer (`forcerendererreload`).
- Documentación bilingüe actualizada para KDE Plasma e Hyprland.
- La bandeja se implementa directamente sobre StatusNotifierItem y ya no
  depende de `libayatana-appindicator`.

### Corregido

- El menú de la bandeja ahora se abre tanto con clic izquierdo como con clic
  derecho en KDE Plasma, DMS y otras bandejas compatibles. Antes el backend
  AppIndicator de Tauri ignoraba el clic izquierdo en Linux.

### Notas

- En Hyprland las reglas se aplican en vivo mediante IPC y no se escriben en la
  configuración de Hyprland, para no pisar archivos gestionados por el usuario o
  por shells como DMS. Tras un `hyprctl reload` manual hay que volver a aplicar un
  perfil; con el arranque automático activado se restaura solo al iniciar sesión.

## 2.1.0 — 2026-11-24

### Añadido

- Selector de idioma en *Opciones*: automático, español, catalán e inglés.
  El modo automático detecta variantes de `es`, variantes de `ca` y usa inglés
  para el resto.
- Traducción completa al catalán de la interfaz, bandeja, notificaciones y CLI.
- Acción **Reconfigurar pantallas** en la bandeja del sistema y en *Opciones →
  Avanzado* para recuperar la imagen cuando los colores se ven mal tras iniciar
  sesión.
- La versión de la aplicación se muestra junto al nombre en la cabecera.
- La tarjeta de pantallas detectadas se puede plegar y recuerda su estado.
- Las AppImages de release se generan también con un flujo de GitHub Actions.

### Cambiado

- Interfaz más compacta (zoom global del 88 %) para escritorios de 1080p y 1440p.
- Al aplicar un perfil solo se envían los cambios necesarios: no se vuelven a
  encender pantallas ya encendidas ni se recolocan las que ya están en su sitio.
- Si el perfil ya coincide con el estado actual no se llama a `kscreen-doctor`.
- Todas las llamadas a `kscreen-doctor` se serializan para evitar lecturas y
  aplicaciones simultáneas.
- La comprobación posterior a aplicar un perfil es más ligera y acotada.
- El refresco automático de la interfaz se pausa cuando la ventana está oculta.
- Sin sondeo en segundo plano: mientras la app está en la bandeja no se consulta
  KScreen. El menú de la bandeja se construye solo con los perfiles y ajustes
  locales, y el estado de pantallas se lee al abrir la ventana, aplicar un perfil
  o ejecutar una acción.

### Corregido

- Se reduce el riesgo de bloqueo de KWin al cambiar de perfil en configuraciones
  con HDR y alta frecuencia de refresco.
