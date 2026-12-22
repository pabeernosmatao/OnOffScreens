# Changelog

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
