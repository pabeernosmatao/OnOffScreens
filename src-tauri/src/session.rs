use std::env;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desktop {
    Kde,
    Hyprland,
    Gnome,
    Niri,
    Unsupported,
}

impl Desktop {
    pub fn code(self) -> &'static str {
        match self {
            Desktop::Kde => "kde",
            Desktop::Hyprland => "hyprland",
            Desktop::Gnome => "gnome",
            Desktop::Niri => "niri",
            Desktop::Unsupported => "unsupported",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Desktop::Kde => "KDE Plasma",
            Desktop::Hyprland => "Hyprland",
            Desktop::Gnome => "GNOME",
            Desktop::Niri => "niri",
            Desktop::Unsupported => "Unsupported",
        }
    }
}

/// Look for an executable in PATH without spawning it.
pub fn binary_in_path(name: &str) -> bool {
    let Some(path) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&path).any(|dir| {
        let candidate = dir.join(name);
        candidate
            .metadata()
            .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    })
}

fn has_desktop_token(value: &str, tokens: &[&str]) -> bool {
    value
        .split(':')
        .map(|part| part.trim().to_ascii_lowercase())
        .any(|part| tokens.iter().any(|token| part == *token))
}

fn contains_ignore_case(value: &str, needle: &str) -> bool {
    value.to_ascii_lowercase().contains(needle)
}

fn detect_from(
    xdg_current_desktop: &str,
    kde_full_session: bool,
    gnome_desktop_session: bool,
    desktop_session: &str,
    has_hyprland_signature: bool,
    has_hyprctl: bool,
    has_kscreen: bool,
    has_gnome_shell: bool,
    has_niri_signature: bool,
    has_niri: bool,
) -> Desktop {
    let hyprland_env = has_hyprland_signature
        || has_desktop_token(xdg_current_desktop, &["hyprland"])
        || contains_ignore_case(desktop_session, "hyprland");
    if hyprland_env {
        return Desktop::Hyprland;
    }

    let niri_env = has_niri_signature
        || has_desktop_token(xdg_current_desktop, &["niri"])
        || contains_ignore_case(desktop_session, "niri");
    if niri_env {
        return Desktop::Niri;
    }

    let kde_env = kde_full_session
        || has_desktop_token(xdg_current_desktop, &["kde", "plasma"])
        || contains_ignore_case(desktop_session, "plasma")
        || contains_ignore_case(desktop_session, "kde");
    if kde_env {
        return Desktop::Kde;
    }

    let gnome_env = gnome_desktop_session
        || has_desktop_token(xdg_current_desktop, &["gnome"])
        || contains_ignore_case(desktop_session, "gnome")
        || contains_ignore_case(desktop_session, "ubuntu");
    if gnome_env {
        return Desktop::Gnome;
    }

    // Fallbacks for sessions that do not advertise XDG_CURRENT_DESKTOP.
    // Inside Hyprland hyprctl only works when the compositor is running, and
    // both tools can be installed at the same time, so prefer Hyprland if its
    // environment signature is present (handled above), otherwise KDE first.
    if has_kscreen {
        Desktop::Kde
    } else if has_hyprctl {
        Desktop::Hyprland
    } else if has_gnome_shell {
        Desktop::Gnome
    } else if has_niri {
        Desktop::Niri
    } else {
        Desktop::Unsupported
    }
}

/// Detect the active desktop session at runtime. The environment variables are
/// the primary source of truth because the same AppImage can be launched from
/// KDE, Hyprland, GNOME or another session without reinstalling anything.
pub fn detect() -> Desktop {
    if let Ok(forced) = env::var("ONOFFSCREENS_BACKEND") {
        match forced.trim().to_ascii_lowercase().as_str() {
            "kde" | "plasma" => return Desktop::Kde,
            "hyprland" | "hypr" => return Desktop::Hyprland,
            "gnome" | "mutter" | "gnome-shell" => return Desktop::Gnome,
            "niri" => return Desktop::Niri,
            "unsupported" | "none" => return Desktop::Unsupported,
            _ => {}
        }
    }

    let desktop_session = {
        let mut value = env::var("DESKTOP_SESSION").unwrap_or_default();
        if let Ok(session) = env::var("XDG_SESSION_DESKTOP") {
            if !session.is_empty() {
                if !value.is_empty() {
                    value.push(':');
                }
                value.push_str(&session);
            }
        }
        value
    };

    detect_from(
        &env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        env::var_os("KDE_FULL_SESSION").is_some()
            || env::var("KDE_FULL_SESSION")
                .map(|value| value.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
        env::var_os("GNOME_DESKTOP_SESSION_ID")
            .map(|value| !value.is_empty())
            .unwrap_or(false),
        &desktop_session,
        env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some(),
        binary_in_path("hyprctl"),
        binary_in_path("kscreen-doctor"),
        binary_in_path("gnome-shell"),
        env::var_os("NIRI_SOCKET").is_some(),
        binary_in_path("niri"),
    )
}

/// Directory where niri keeps its default configuration. Shells such as DMS
/// include their own files from the main config, so opening the main config is
/// independent of the shell in use.
pub fn niri_config_dir() -> std::path::PathBuf {
    dirs::config_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join(".config")))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("niri")
}

pub fn niri_active_config_path() -> Option<std::path::PathBuf> {
    if let Some(path) = env::var_os("NIRI_CONFIG") {
        let path = std::path::PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let path = niri_config_dir().join("config.kdl");
    path.is_file().then_some(path)
}

/// Directory where Hyprland keeps its default configuration. Custom shells
/// (DMS, for example) may keep their Lua config somewhere else, so this is
/// only a fallback for opening a settings file, never for applying rules.
pub fn hyprland_config_dir() -> std::path::PathBuf {
    dirs::config_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join(".config")))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("hypr")
}

fn config_from_cmdline(
    args: &[String],
    cwd: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    for (index, arg) in args.iter().enumerate() {
        let value: Option<&str> = if arg == "-c" || arg == "--config" {
            args.get(index + 1).map(String::as_str)
        } else {
            arg.strip_prefix("--config=")
        };
        if let Some(value) = value {
            let path = std::path::PathBuf::from(value);
            let path = if path.is_absolute() {
                path
            } else {
                cwd?.join(path)
            };
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

/// Socket where Hyprland publishes compositor events (config reloads, monitor
/// hotplug, ...). Used to keep the startup-restored profile alive across the
/// config reloads that shells perform while the session is coming up.
pub fn hyprland_event_socket() -> Option<std::path::PathBuf> {
    let signature = env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
    let mut candidates = Vec::new();
    if let Some(runtime) = env::var_os("XDG_RUNTIME_DIR") {
        candidates.push(
            std::path::PathBuf::from(runtime)
                .join("hypr")
                .join(&signature)
                .join(".socket2.sock"),
        );
    }
    candidates.push(
        std::path::PathBuf::from("/tmp/hypr")
            .join(&signature)
            .join(".socket2.sock"),
    );
    candidates.into_iter().find(|path| path.exists())
}

/// Path of the Lua/Hyprlang config the running compositor was actually
/// started with (including `--config` or `HYPRLAND_CONFIG` used by custom
/// shells). Best effort: returns None when the compositor does not expose it.
pub fn hyprland_active_config_path() -> Option<std::path::PathBuf> {
    if let Some(path) = env::var_os("HYPRLAND_CONFIG") {
        let path = std::path::PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let output = Command::new("hyprctl")
        .args(["-j", "instances"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let instances: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let pid = instances
        .as_array()?
        .iter()
        .find_map(|instance| instance.get("pid")?.as_u64())?;
    let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let args: Vec<String> = cmdline
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect();
    let cwd = std::fs::read_link(format!("/proc/{pid}/cwd")).ok();
    config_from_cmdline(&args, cwd.as_deref())
}

/// Detect whether the running compositor exposes the Lua API (`hl.monitor`).
/// This must not depend on where the config file lives: shells like DMS keep
/// their own Lua elsewhere. Probing `hyprctl eval` talks to the live instance.
pub fn hyprland_uses_lua() -> bool {
    if let Ok(output) = Command::new("hyprctl").args(["eval", "return 0"]).output() {
        if output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "ok" {
            return true;
        }
    }

    // If eval is not available (legacy parser) or the probe failed, use
    // version/config hints. The apply path itself will report a missing tool
    // later.
    if let Ok(output) = Command::new("hyprctl").arg("version").output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(version) = parse_hyprland_version(&text) {
                return version >= (0, 57, 0);
            }
        }
    }
    let dir = hyprland_config_dir();
    dir.join("hyprland.lua").is_file() || !dir.join("hyprland.conf").is_file()
}

fn parse_hyprland_version(text: &str) -> Option<(u32, u32, u32)> {
    let first_line = text.lines().next()?;
    let version = first_line.split_whitespace().find(|part| {
        part.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
            && part.chars().any(|c| c == '.')
    })?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts
        .next()
        .and_then(|p| p.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|p| p.parse().ok())
        .unwrap_or(0);
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_hyprland_from_environment() {
        assert_eq!(
            detect_from(
                "Hyprland",
                false,
                false,
                "hyprland-uwsm",
                true,
                true,
                true,
                true,
                false,
                true
            ),
            Desktop::Hyprland
        );
        assert_eq!(
            detect_from("", false, false, "", true, false, false, false, false, false),
            Desktop::Hyprland
        );
    }

    #[test]
    fn detects_niri_from_environment() {
        assert_eq!(
            detect_from(
                "niri",
                false,
                false,
                "/usr/share/wayland-sessions/niri.desktop",
                false,
                true,
                true,
                true,
                true,
                true
            ),
            Desktop::Niri
        );
        assert_eq!(
            detect_from("", false, false, "", false, true, true, true, true, true),
            Desktop::Niri
        );
    }

    #[test]
    fn detects_kde_from_environment() {
        assert_eq!(
            detect_from(
                "KDE",
                true,
                false,
                "plasma",
                false,
                true,
                false,
                true,
                false,
                false
            ),
            Desktop::Kde
        );
        assert_eq!(
            detect_from(
                "KDE",
                false,
                false,
                "plasmawayland",
                false,
                false,
                true,
                true,
                false,
                false
            ),
            Desktop::Kde
        );
    }

    #[test]
    fn detects_gnome_from_environment() {
        assert_eq!(
            detect_from(
                "GNOME",
                false,
                false,
                "/usr/share/wayland-sessions/gnome.desktop:GNOME",
                false,
                true,
                true,
                true,
                false,
                false
            ),
            Desktop::Gnome
        );
        assert_eq!(
            detect_from(
                "ubuntu:GNOME",
                false,
                false,
                "ubuntu",
                false,
                true,
                true,
                true,
                false,
                false
            ),
            Desktop::Gnome
        );
        assert_eq!(
            detect_from("", false, true, "", false, false, false, false, false, false),
            Desktop::Gnome
        );
    }

    #[test]
    fn detects_installed_tools_as_fallback() {
        assert_eq!(
            detect_from("", false, false, "", false, false, true, true, false, false),
            Desktop::Kde
        );
        assert_eq!(
            detect_from("", false, false, "", false, true, false, true, false, false),
            Desktop::Hyprland
        );
        assert_eq!(
            detect_from("", false, false, "", false, false, false, true, false, false),
            Desktop::Gnome
        );
        assert_eq!(
            detect_from("", false, false, "", false, false, false, false, false, true),
            Desktop::Niri
        );
        assert_eq!(
            detect_from(
                "",
                false,
                false,
                "",
                false,
                false,
                false,
                false,
                false,
                false
            ),
            Desktop::Unsupported
        );
    }

    #[test]
    fn finds_config_path_in_hyprland_cmdline() {
        let file = std::env::temp_dir().join(format!(
            "onoffscreens-session-test-{}.lua",
            std::process::id()
        ));
        std::fs::write(&file, "").unwrap();
        let args = vec![
            "Hyprland".to_string(),
            "--config".to_string(),
            file.to_string_lossy().into_owned(),
        ];
        assert_eq!(config_from_cmdline(&args, None), Some(file.clone()));
        let args = vec!["Hyprland".to_string(), format!("-c{}", file.display())];
        assert_eq!(config_from_cmdline(&args, None), None);
        let _ = std::fs::remove_file(file);
    }
}
