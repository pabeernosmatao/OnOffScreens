use crate::displays::Output;
use crate::fsutil::write_atomic;
use crate::lang::{self, Lang};
use crate::model::{MapFile, Profile, ProfileInput, ProfilesFile};
use crate::paths;
use crate::session;

fn load_file_raw() -> ProfilesFile {
    std::fs::read_to_string(paths::profiles_path())
        .ok()
        .and_then(|text| serde_json::from_str::<ProfilesFile>(&text).ok())
        .unwrap_or_default()
}

fn looks_like_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    bytes.iter().enumerate().all(|(index, byte)| {
        if matches!(index, 8 | 13 | 18 | 23) {
            *byte == b'-'
        } else {
            byte.is_ascii_hexdigit()
        }
    })
}

fn looks_like_edid_hash(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Infer the desktop backend of profiles created before profiles stored a
/// `backend` field. Names with a desktop suffix (for example `Triple_Niri` or
/// `Todas_Gnome`) are honoured first, then KDE UUIDs and EDID hashes.
fn infer_backend(profile: &Profile) -> Option<&'static str> {
    let name = profile.name.to_lowercase();
    if name.contains("niri") {
        return Some("niri");
    }
    if name.contains("gnome") || name.contains("mutter") {
        return Some("gnome");
    }
    if name.contains("hypr") {
        return Some("hyprland");
    }
    if name.contains("kde") || name.contains("plasma") {
        return Some("kde");
    }
    if !profile.screens.is_empty()
        && profile
            .screens
            .iter()
            .all(|screen| looks_like_uuid(screen))
    {
        return Some("kde");
    }
    if !profile.screens.is_empty()
        && profile
            .screens
            .iter()
            .all(|screen| looks_like_edid_hash(screen))
    {
        return Some("hyprland");
    }
    None
}

const KNOWN_BACKENDS: [&str; 4] = ["kde", "hyprland", "gnome", "niri"];

fn normalize_backends(raw: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for value in raw {
        let code = match value.trim().to_ascii_lowercase().as_str() {
            "kde" | "plasma" => "kde",
            "hyprland" | "hypr" => "hyprland",
            "gnome" | "mutter" | "gnome-shell" => "gnome",
            "niri" => "niri",
            _ => continue,
        };
        if !out.iter().any(|existing| existing == code) {
            out.push(code.to_string());
        }
    }
    // Keep a stable order matching the UI.
    KNOWN_BACKENDS
        .iter()
        .filter(|code| out.iter().any(|value| value == **code))
        .map(|code| (*code).to_string())
        .collect()
}

fn normalize_profile_backends(file: &mut ProfilesFile) -> bool {
    let current = session::detect().code();
    let mut changed = false;
    for profile in &mut file.profiles {
        let normalized = normalize_backends(&profile.backends);
        let next = if normalized.is_empty() {
            vec![infer_backend(profile).unwrap_or(current).to_string()]
        } else {
            normalized
        };
        if profile.backends != next {
            profile.backends = next;
            changed = true;
        }
    }
    changed
}

pub fn load_file() -> ProfilesFile {
    let mut file = load_file_raw();
    normalize_profile_backends(&mut file);
    file
}

/// Profiles enabled for the active desktop (shown in the window, tray and CLI).
pub fn for_backend(profiles: Vec<Profile>, backend: &str) -> Vec<Profile> {
    profiles
        .into_iter()
        .filter(|profile| profile.supports(backend))
        .collect()
}

/// Profiles not enabled for the active desktop. The UI can optionally show
/// them so they can be applied (and enabled here) too.
pub fn hidden_for_backend(profiles: Vec<Profile>, backend: &str) -> Vec<Profile> {
    profiles
        .into_iter()
        .filter(|profile| !profile.supports(backend))
        .collect()
}

fn save_file(file: &ProfilesFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(file).map_err(|e| e.to_string())?;
    write_atomic(&paths::profiles_path(), &text).map_err(|e| e.to_string())
}

pub fn find(id: &str) -> Option<Profile> {
    load_file().profiles.into_iter().find(|p| p.id == id)
}

fn default_profiles(outputs: &[Output], map: &MapFile, backend: &str) -> Vec<Profile> {
    let lang = lang::current();
    let mut profiles = Vec::new();
    let connected: Vec<&Output> = outputs.iter().filter(|o| o.connected).collect();
    if connected.is_empty() {
        return profiles;
    }

    let all_screens: Vec<String> = connected.iter().map(|o| o.uuid.clone()).collect();
    profiles.push(Profile {
        id: uuid::Uuid::new_v4().to_string(),
        name: match lang {
            Lang::Es => "Todas".to_string(),
            Lang::Ca => "Totes".to_string(),
            Lang::En => "All".to_string(),
        },
        screens: all_screens,
        backends: vec![backend.to_string()],
    });

    for output in &connected {
        let number = map
            .screens
            .get(&output.uuid)
            .map(|s| s.num.to_string())
            .unwrap_or_else(|| "?".to_string());
        let name = match lang {
            Lang::Es => format!("Solo {} ({})", number, output.name),
            Lang::Ca => format!("Només {} ({})", number, output.name),
            Lang::En => format!("Only {} ({})", number, output.name),
        };
        profiles.push(Profile {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            screens: vec![output.uuid.clone()],
            backends: vec![backend.to_string()],
        });
    }
    profiles
}

/// Parse the old `perfiles.conf` so existing users keep their profiles.
fn migrate_legacy(outputs: &[Output], map: &MapFile, backend: &str) -> Vec<Profile> {
    let Ok(text) = std::fs::read_to_string(paths::legacy_profiles_path()) else {
        return Vec::new();
    };
    let mut profiles = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() || !line.contains('=') {
            continue;
        }
        let (name, value) = line.split_once('=').unwrap();
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let mut screens: Vec<String> = Vec::new();
        for item in value.replace(';', ",").split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let uuid = if let Ok(number) = item.parse::<u32>() {
                map.screens
                    .iter()
                    .find(|(_, screen)| screen.num == number)
                    .map(|(uuid, _)| uuid.clone())
            } else {
                map.screens
                    .iter()
                    .find(|(_, screen)| screen.name == item)
                    .map(|(uuid, _)| uuid.clone())
                    .or_else(|| {
                        outputs
                            .iter()
                            .find(|o| o.name == item)
                            .map(|o| o.uuid.clone())
                    })
                    .or_else(|| map.screens.contains_key(item).then(|| item.to_string()))
            };
            if let Some(uuid) = uuid {
                if !screens.contains(&uuid) {
                    screens.push(uuid);
                }
            }
        }
        if !screens.is_empty() {
            profiles.push(Profile {
                id: uuid::Uuid::new_v4().to_string(),
                name: name.to_string(),
                screens,
                backends: vec![backend.to_string()],
            });
        }
    }
    profiles
}

/// Load profiles, creating the JSON file on first run. If an old
/// `perfiles.conf` exists its profiles are imported once.
pub fn ensure(outputs: &[Output], map: &MapFile) -> Result<Vec<Profile>, String> {
    let backend = session::detect().code().to_string();
    if paths::profiles_path().exists() {
        let raw = std::fs::read_to_string(paths::profiles_path()).unwrap_or_default();
        let mut file = serde_json::from_str::<ProfilesFile>(&raw).unwrap_or_default();
        let normalized = normalize_profile_backends(&mut file);
        // Rewrite files that still use the legacy single "backend" field so
        // the migration to the multi-desktop "backends" list is persisted.
        let has_legacy_field = serde_json::from_str::<serde_json::Value>(&raw)
            .ok()
            .and_then(|value| {
                value
                    .get("profiles")
                    .and_then(|profiles| profiles.as_array())
                    .map(|profiles| {
                        profiles
                            .iter()
                            .any(|profile| profile.get("backend").is_some())
                    })
            })
            .unwrap_or(false);
        if normalized || has_legacy_field {
            save_file(&file)?;
        }
        return Ok(file.profiles);
    }

    let mut profiles = migrate_legacy(outputs, map, &backend);
    if profiles.is_empty() {
        profiles = default_profiles(outputs, map, &backend);
    }
    // Do not persist an empty list: if there are no connected screens yet we
    // want to retry the migration/default generation on a later launch.
    if profiles.is_empty() {
        return Ok(profiles);
    }
    let file = ProfilesFile {
        version: 1,
        profiles: profiles.clone(),
    };
    save_file(&file)?;
    Ok(profiles)
}

pub fn save_profile(input: ProfileInput) -> Result<Profile, String> {
    let lang = lang::current();
    let strings = lang::strings(lang);
    let name = input.name.trim();
    if name.is_empty() {
        return Err(strings.empty_name.to_string());
    }
    if input.screens.is_empty() {
        return Err(strings.no_screens.to_string());
    }
    let backends = normalize_backends(&input.backends);
    if backends.is_empty() {
        return Err(strings.no_backends.to_string());
    }

    let mut file = load_file();
    let mut screens: Vec<String> = Vec::new();
    for uuid in input.screens {
        if !screens.contains(&uuid) {
            screens.push(uuid);
        }
    }

    let id = input.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let existing_index = file.profiles.iter().position(|p| p.id == id);

    // The same name can exist in disjoint desktop sets, but not in a desktop
    // where both profiles would be shown together.
    if file.profiles.iter().any(|profile| {
        profile.id != id
            && profile.name.eq_ignore_ascii_case(name)
            && profile
                .backends
                .iter()
                .any(|backend| backends.contains(backend))
    }) {
        return Err(strings.duplicate_name.to_string());
    }

    if let Some(index) = existing_index {
        let existing = &mut file.profiles[index];
        existing.name = name.to_string();
        existing.screens = screens;
        existing.backends = backends;
    } else {
        file.profiles.push(Profile {
            id: id.clone(),
            name: name.to_string(),
            screens,
            backends,
        });
    }

    save_file(&file)?;
    Ok(file
        .profiles
        .into_iter()
        .find(|p| p.id == id)
        .expect("profile just saved"))
}

pub fn delete_profile(id: &str) -> Result<(), String> {
    let mut file = load_file();
    let before = file.profiles.len();
    file.profiles.retain(|p| p.id != id);
    if file.profiles.len() == before {
        return Err(lang::strings(lang::current()).profile_not_found.to_string());
    }
    save_file(&file)
}

fn backend_display_name(backend: &str) -> &str {
    match backend {
        "kde" => "KDE",
        "hyprland" => "Hyprland",
        "gnome" => "GNOME",
        "niri" => "niri",
        other => other,
    }
}

/// Enable an existing profile for another desktop (used when a hidden profile
/// is applied from a desktop it was not originally enabled for). Returns
/// `true` when the profile was updated. If another profile with the same name
/// is already enabled on that desktop, a backend suffix is added to keep names
/// unambiguous.
pub fn enable_for_backend(id: &str, backend: &str) -> Result<bool, String> {
    let mut file = load_file();
    let Some(index) = file.profiles.iter().position(|p| p.id == id) else {
        return Err(lang::strings(lang::current()).profile_not_found.to_string());
    };
    if file.profiles[index].supports(backend) {
        return Ok(false);
    }
    let original_name = file.profiles[index].name.clone();
    let has_conflict = |file: &ProfilesFile, candidate: &str| {
        file.profiles.iter().any(|profile| {
            profile.id != id
                && profile.supports(backend)
                && profile.name.eq_ignore_ascii_case(candidate)
        })
    };
    let mut name = original_name.clone();
    if has_conflict(&file, &name) {
        let suffix = backend_display_name(backend);
        name = format!("{original_name} ({suffix})");
        let mut counter = 2;
        while has_conflict(&file, &name) {
            name = format!("{original_name} ({suffix} {counter})");
            counter += 1;
        }
    }
    let mut backends = file.profiles[index].backends.clone();
    backends.push(backend.to_string());
    file.profiles[index].backends = normalize_backends(&backends);
    file.profiles[index].name = name;
    save_file(&file)?;
    Ok(true)
}


#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &str, screens: &[&str]) -> Profile {
        Profile {
            id: name.to_string(),
            name: name.to_string(),
            screens: screens.iter().map(|screen| screen.to_string()).collect(),
            backends: Vec::new(),
        }
    }

    #[test]
    fn infers_backend_from_name_and_screen_ids() {
        assert_eq!(
            infer_backend(&profile(
                "Triple_Niri",
                &["dda4bbc34cae3b03cc24e39179204ee0"]
            )),
            Some("niri")
        );
        assert_eq!(
            infer_backend(&profile(
                "Todas_Gnome",
                &["dda4bbc34cae3b03cc24e39179204ee0"]
            )),
            Some("gnome")
        );
        assert_eq!(
            infer_backend(&profile(
                "Cine_Hyprland",
                &["dda4bbc34cae3b03cc24e39179204ee0"]
            )),
            Some("hyprland")
        );
        assert_eq!(
            infer_backend(&profile(
                "Simracing",
                &[
                    "5a17ffe5-df1a-4c10-ba6c-3894ca1eb934",
                    "37c99b30-6f47-42fa-bee2-f25acb3b4e8d"
                ]
            )),
            Some("kde")
        );
        assert_eq!(
            infer_backend(&profile(
                "Generic",
                &["dda4bbc34cae3b03cc24e39179204ee0"]
            )),
            Some("hyprland")
        );
    }

    #[test]
    fn filters_profiles_by_backend_and_hidden_list() {
        let mut a = profile("A", &[]);
        a.backends = vec!["niri".to_string()];
        let mut b = profile("B", &[]);
        b.backends = vec!["kde".to_string()];
        let mut c = profile("C", &[]);
        c.backends = vec!["kde".to_string(), "niri".to_string()];
        let filtered = for_backend(vec![a.clone(), b.clone(), c.clone()], "niri");
        let names: Vec<&str> = filtered.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["A", "C"]);

        let hidden = hidden_for_backend(vec![a, b, c], "niri");
        let hidden_names: Vec<&str> = hidden.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(hidden_names, vec!["B"]);
    }

    #[test]
    fn normalizes_backend_lists_in_stable_order() {
        let normalized = normalize_backends(&[
            "niri".to_string(),
            "plasma".to_string(),
            "niri".to_string(),
            "hypr".to_string(),
            "unknown".to_string(),
        ]);
        assert_eq!(normalized, vec!["kde", "hyprland", "niri"]);
    }
}
