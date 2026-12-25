use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn default_version() -> u32 {
    1
}

fn tray_default() -> bool {
    true
}

fn lang_default() -> String {
    "auto".to_string()
}

fn share_last_profile_default() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", from = "ProfileRepr")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub screens: Vec<String>,
    /// Desktop backends this profile is enabled for ("kde", "hyprland",
    /// "gnome" and/or "niri").
    #[serde(default)]
    pub backends: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileRepr {
    id: String,
    name: String,
    #[serde(default)]
    screens: Vec<String>,
    #[serde(default)]
    backends: Vec<String>,
    /// Legacy single-backend field written by 5.0.0 before profiles could be
    /// enabled for several desktops.
    #[serde(default)]
    backend: Option<String>,
}

impl From<ProfileRepr> for Profile {
    fn from(repr: ProfileRepr) -> Self {
        let mut backends = repr.backends;
        if backends.is_empty() {
            if let Some(backend) = repr.backend {
                let backend = backend.trim();
                if !backend.is_empty() {
                    backends.push(backend.to_string());
                }
            }
        }
        Self {
            id: repr.id,
            name: repr.name,
            screens: repr.screens,
            backends,
        }
    }
}

impl Profile {
    pub fn supports(&self, backend: &str) -> bool {
        self.backends.iter().any(|value| value == backend)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfilesFile {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub profiles: Vec<Profile>,
}

impl Default for ProfilesFile {
    fn default() -> Self {
        Self {
            version: 1,
            profiles: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInput {
    pub id: Option<String>,
    pub name: String,
    pub screens: Vec<String>,
    #[serde(default)]
    pub backends: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "tray_default")]
    pub tray: bool,
    #[serde(default)]
    pub last_profile: Option<String>,
    /// Number of times each profile has been applied, keyed by profile id.
    #[serde(default)]
    pub profile_usage: BTreeMap<String, u64>,
    /// Last applied profile for each desktop backend, keyed by backend code.
    #[serde(default)]
    pub last_profiles: BTreeMap<String, String>,
    /// When true (default), the most recent profile applied on any desktop is
    /// restored on every desktop. When false, each desktop remembers its own
    /// last applied profile.
    #[serde(default = "share_last_profile_default")]
    pub share_last_profile: bool,
    /// "auto", "es", "ca" or "en".
    #[serde(default = "lang_default")]
    pub lang: String,
}

impl Settings {
    /// Last applied profile that still exists in `profiles`. The most recently
    /// applied profile is global (`lastProfile`), so choosing a profile on one
    /// desktop also restores it on another desktop at the next login. The
    /// per-backend `lastProfiles` map is kept as a fallback for older configs or
    /// when the global profile is not enabled for `backend`.
    pub fn last_profile_id(&self, backend: &str, profiles: &[Profile]) -> Option<String> {
        let valid = |id: &str| {
            profiles
                .iter()
                .any(|profile| profile.id == id && profile.supports(backend))
        };
        if self.share_last_profile {
            if let Some(id) = self.last_profile.as_deref().filter(|id| valid(id)) {
                return Some(id.to_string());
            }
        }
        if let Some(id) = self.last_profiles.get(backend).filter(|id| valid(id)) {
            return Some(id.clone());
        }
        if !self.share_last_profile {
            return self
                .last_profile
                .as_deref()
                .filter(|id| valid(id))
                .map(str::to_string);
        }
        None
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            tray: true,
            last_profile: None,
            profile_usage: BTreeMap::new(),
            last_profiles: BTreeMap::new(),
            share_last_profile: true,
            lang: lang_default(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    pub uuid: String,
    pub name: String,
    pub number: Option<u32>,
    pub connected: bool,
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
    pub primary: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub screens: Vec<Screen>,
    pub profiles: Vec<Profile>,
    /// Profiles not enabled for the current desktop. The UI can optionally
    /// show them so they can be applied and enabled here too.
    pub hidden_profiles: Vec<Profile>,
    pub active_profile_id: Option<String>,
    pub settings: Settings,
    pub autostart: bool,
    pub tray_running: bool,
    pub lang: String,
    pub backend: String,
    pub backend_label: String,
    pub backend_error: Option<String>,
    pub version: String,
    pub config_path: String,
    pub map_path: String,
    pub config_dir: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapScreen {
    pub num: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Stable EDID hash for this monitor, used to translate profile screen IDs
    /// between desktops (KDE uses KScreen UUIDs while Hyprland, GNOME and niri
    /// use the EDID hash).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edid: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapFile {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub screens: BTreeMap<String, MapScreen>,
}

impl Default for MapFile {
    fn default() -> Self {
        Self {
            version: 1,
            screens: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_without_profile_usage_still_load() {
        let settings: Settings =
            serde_json::from_str(r#"{"tray":true,"lastProfile":null,"lang":"es"}"#).unwrap();
        assert!(settings.profile_usage.is_empty());
        assert!(settings.last_profiles.is_empty());
        assert!(settings.share_last_profile);
    }

    #[test]
    fn profile_accepts_legacy_single_backend_and_new_backends_list() {
        let legacy: Profile = serde_json::from_str(
            r#"{"id":"a","name":"A","screens":[],"backend":"niri"}"#,
        )
        .unwrap();
        assert_eq!(legacy.backends, vec!["niri"]);

        let multi: Profile = serde_json::from_str(
            r#"{"id":"b","name":"B","screens":[],"backends":["kde","niri"]}"#,
        )
        .unwrap();
        assert_eq!(multi.backends, vec!["kde", "niri"]);
        assert!(multi.supports("kde"));
        assert!(multi.supports("niri"));
        assert!(!multi.supports("gnome"));
    }

    #[test]
    fn last_profile_is_tracked_per_backend_and_ignores_foreign_profiles() {
        let profile = |id: &str, backend: &str| Profile {
            id: id.to_string(),
            name: id.to_string(),
            screens: vec![],
            backends: vec![backend.to_string()],
        };
        let profiles = vec![profile("a", "kde"), profile("b", "niri")];
        let settings: Settings = serde_json::from_str(
            r#"{"tray":true,"lastProfile":"b","lastProfiles":{"kde":"a","niri":"b"},"lang":"es"}"#,
        )
        .unwrap();
        assert_eq!(settings.last_profile_id("kde", &profiles).as_deref(), Some("a"));
        assert_eq!(settings.last_profile_id("niri", &profiles).as_deref(), Some("b"));
        assert_eq!(settings.last_profile_id("gnome", &profiles), None);

        let legacy: Settings =
            serde_json::from_str(r#"{"tray":true,"lastProfile":"b","lang":"es"}"#).unwrap();
        assert_eq!(legacy.last_profile_id("niri", &profiles).as_deref(), Some("b"));
        assert_eq!(legacy.last_profile_id("kde", &profiles), None);
    }

    #[test]
    fn global_last_profile_wins_over_older_per_backend_choice() {
        let triple = Profile {
            id: "triple".to_string(),
            name: "Triple".to_string(),
            screens: vec![],
            backends: vec!["kde".to_string(), "niri".to_string()],
        };
        let cine = Profile {
            id: "cine".to_string(),
            name: "Cine".to_string(),
            screens: vec![],
            backends: vec!["kde".to_string()],
        };
        let profiles = vec![triple, cine];
        let settings: Settings = serde_json::from_str(
            r#"{"tray":true,"lastProfile":"triple","lastProfiles":{"kde":"cine","niri":"triple"},"lang":"es"}"#,
        )
        .unwrap();
        assert_eq!(
            settings.last_profile_id("kde", &profiles).as_deref(),
            Some("triple")
        );
        assert_eq!(
            settings.last_profile_id("niri", &profiles).as_deref(),
            Some("triple")
        );

        let separate: Settings = serde_json::from_str(
            r#"{"tray":true,"shareLastProfile":false,"lastProfile":"triple","lastProfiles":{"kde":"cine","niri":"triple"},"lang":"es"}"#,
        )
        .unwrap();
        assert!(!separate.share_last_profile);
        assert_eq!(
            separate.last_profile_id("kde", &profiles).as_deref(),
            Some("cine")
        );
        assert_eq!(
            separate.last_profile_id("niri", &profiles).as_deref(),
            Some("triple")
        );
    }
}
