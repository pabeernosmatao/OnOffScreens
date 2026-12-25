pub mod gnome;
pub mod hyprland;
pub mod kde;
pub mod niri;

use crate::fsutil::write_atomic;
use crate::lang;
use crate::model::{MapFile, MapScreen};
use crate::paths;
use crate::session::{self, Desktop};
use md5::{Digest, Md5};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Output {
    pub uuid: String,
    pub name: String,
    /// Selector passed to the compositor when creating a monitor rule. KDE
    /// uses the output name; Hyprland prefers a `desc:` selector so rules keep
    /// matching the monitor if it is moved to another port.
    pub selector: String,
    pub connected: bool,
    pub enabled: bool,
    pub priority: i64,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
    pub primary: bool,
}

pub fn read_outputs() -> Result<Vec<Output>, String> {
    #[cfg(debug_assertions)]
    if std::env::var_os("ONOFFSCREENS_MOCK").is_some() {
        return Ok(mock_outputs());
    }

    match session::detect() {
        Desktop::Kde => kde::read_outputs(),
        Desktop::Hyprland => hyprland::read_outputs(),
        Desktop::Gnome => gnome::read_outputs(),
        Desktop::Niri => niri::read_outputs(),
        Desktop::Unsupported => {
            Err(lang::strings(lang::current()).unsupported_desktop.to_string())
        }
    }
}

fn order_by_position<'a>(outputs: &[&'a Output]) -> Vec<&'a Output> {
    let mut rows: BTreeMap<i32, Vec<&Output>> = BTreeMap::new();
    for output in outputs {
        rows.entry(output.y).or_default().push(output);
    }
    if rows.is_empty() {
        return Vec::new();
    }

    // Main row: the one with most screens, then the widest, then the lowest
    // priority value. Mirrors the original Python algorithm.
    let main_y = rows
        .iter()
        .max_by_key(|(_, row)| {
            let width: i32 = row.iter().map(|o| o.width.max(1)).sum();
            let priority = row.iter().map(|o| o.priority).min().unwrap_or(99);
            (row.len(), width, -priority)
        })
        .map(|(y, _)| *y)
        .unwrap_or(0);

    let mut ordered = Vec::new();
    let mut main_row = rows.get(&main_y).cloned().unwrap_or_default();
    main_row.sort_by_key(|o| (o.x, o.name.clone()));
    ordered.extend(main_row);
    for (y, row) in rows.iter_mut() {
        if *y == main_y {
            continue;
        }
        row.sort_by_key(|o| (o.x, o.name.clone()));
        ordered.extend(row.iter().copied());
    }
    ordered
}

fn is_edid_hash(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn normalized_connector_name(name: &str) -> String {
    let name = name.trim();
    if let Some(rest) = name.strip_prefix("HDMI-A-") {
        format!("HDMI-{rest}")
    } else {
        name.to_string()
    }
}

fn read_edid_hash(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() < 128
        || !bytes.starts_with(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00])
    {
        return None;
    }
    let digest = Md5::digest(&bytes);
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    Some(hex)
}

/// EDID hash for a connector name as exposed by the active compositor. Mutter
/// uses `HDMI-1` while DRM/KDE/Hyprland/niri use `HDMI-A-1`, so normalize names.
fn edid_hash_for_connector(name: &str) -> Option<String> {
    let drm = Path::new("/sys/class/drm");
    let wanted = normalized_connector_name(name);
    let mut normalized_match: Option<String> = None;
    for entry in std::fs::read_dir(drm).ok()?.flatten() {
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();
        let Some((card, connector)) = file_name.split_once('-') else {
            continue;
        };
        if !card.starts_with("card") {
            continue;
        }
        if connector == name {
            if let Some(id) = read_edid_hash(&entry.path().join("edid")) {
                return Some(id);
            }
        } else if normalized_connector_name(connector) == wanted && normalized_match.is_none() {
            normalized_match = read_edid_hash(&entry.path().join("edid"));
        }
    }
    normalized_match
}

fn output_edid_hash(output: &Output) -> Option<String> {
    edid_hash_for_connector(&output.name)
        .or_else(|| is_edid_hash(&output.uuid).then(|| output.uuid.to_ascii_lowercase()))
}

/// Translate profile screen IDs to the IDs used by the current desktop while
/// preserving unmatched IDs (for disconnected screens). KDE uses KScreen UUIDs
/// while Hyprland, GNOME and niri use the EDID hash; the screen map and EDID
/// let the same profile work across all of them.
pub fn translate_profile_screens(
    all_outputs: &[Output],
    screens: &[String],
    map: &MapFile,
) -> Vec<String> {
    let connected: Vec<&Output> = all_outputs
        .iter()
        .filter(|o| o.connected && !o.name.is_empty())
        .collect();
    let mut result: Vec<String> = Vec::new();
    for screen in screens {
        if connected.iter().any(|output| output.uuid == *screen) {
            if !result.contains(screen) {
                result.push(screen.clone());
            }
            continue;
        }
        let profile_entry = map.screens.get(screen);
        let profile_name = profile_entry.map(|entry| normalized_connector_name(&entry.name));
        let profile_edid = profile_entry
            .and_then(|entry| entry.edid.clone())
            .or_else(|| is_edid_hash(screen).then(|| screen.to_ascii_lowercase()));
        let matches_edid = |output: &Output| {
            let output_edid = output_edid_hash(output);
            let edid_match = match (profile_edid.as_deref(), output_edid.as_deref()) {
                (Some(left), Some(right)) => left.eq_ignore_ascii_case(right),
                _ => false,
            };
            let direct_edid_match = is_edid_hash(screen)
                && output_edid
                    .as_deref()
                    .map(|id| id.eq_ignore_ascii_case(screen))
                    .unwrap_or(false);
            edid_match || direct_edid_match
        };
        let matched = connected
            .iter()
            .copied()
            .find(|output| matches_edid(output))
            .or_else(|| {
                let profile_name = profile_name.as_deref()?;
                connected
                    .iter()
                    .copied()
                    .find(|output| normalized_connector_name(&output.name) == profile_name)
            });
        if let Some(output) = matched {
            if !result.contains(&output.uuid) {
                result.push(output.uuid.clone());
            }
        } else if !result.contains(screen) {
            result.push(screen.clone());
        }
    }
    result
}

/// Resolve the profile screen IDs that correspond to connected outputs of the
/// active desktop.
pub fn resolve_profile_screens(all_outputs: &[Output], screens: &[String]) -> Vec<String> {
    let map = load_map();
    let connected: HashSet<&str> = all_outputs
        .iter()
        .filter(|o| o.connected && !o.name.is_empty())
        .map(|o| o.uuid.as_str())
        .collect();
    translate_profile_screens(all_outputs, screens, &map)
        .into_iter()
        .filter(|uuid| connected.contains(uuid.as_str()))
        .collect()
}

pub fn load_map() -> MapFile {
    std::fs::read_to_string(paths::map_path())
        .ok()
        .and_then(|text| serde_json::from_str::<MapFile>(&text).ok())
        .unwrap_or_default()
}

fn save_map(map: &MapFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
    write_atomic(&paths::map_path(), &text).map_err(|e| e.to_string())
}

/// Refresh and persist the stable number <-> monitor ID map. Existing screens
/// keep their number and their original geometry (used to pack profiles).
pub fn refresh_map(outputs: &[Output], rebuild: bool) -> Result<MapFile, String> {
    let mut map = if rebuild {
        MapFile::default()
    } else {
        load_map()
    };
    let before = serde_json::to_string(&map.screens).unwrap_or_default();

    let connected: Vec<&Output> = outputs
        .iter()
        .filter(|o| o.connected && !o.name.is_empty())
        .collect();

    for output in &connected {
        let edid = output_edid_hash(output);
        if let Some(entry) = map.screens.get_mut(&output.uuid) {
            if entry.name != output.name {
                entry.name = output.name.clone();
            }
            if let Some(edid) = &edid {
                if entry.edid.as_deref() != Some(edid.as_str()) {
                    entry.edid = Some(edid.clone());
                }
            }
        }
    }

    let fresh: Vec<&Output> = connected
        .iter()
        .copied()
        .filter(|o| !map.screens.contains_key(&o.uuid))
        .collect();

    if !fresh.is_empty() {
        let mut used: HashSet<u32> = map.screens.values().map(|s| s.num).collect();
        let mut free = 1u32;
        for output in order_by_position(&fresh) {
            while used.contains(&free) {
                free += 1;
            }
            map.screens.insert(
                output.uuid.clone(),
                MapScreen {
                    num: free,
                    name: output.name.clone(),
                    x: output.x,
                    y: output.y,
                    w: output.width.max(1),
                    h: output.height.max(1),
                    edid: output_edid_hash(output),
                },
            );
            used.insert(free);
        }
    }

    let after = serde_json::to_string(&map.screens).unwrap_or_default();
    if before != after || rebuild {
        save_map(&map)?;
    }
    Ok(map)
}

fn plan_layout(targets: &[&Output], map: &MapFile) -> HashMap<String, (i32, i32)> {
    let mut rows: BTreeMap<i32, Vec<(i32, i32, i32, String)>> = BTreeMap::new();
    for output in targets {
        let (x, y, width, height) = map
            .screens
            .get(&output.uuid)
            .map(|s| (s.x, s.y, s.w.max(1), s.h.max(1)))
            .unwrap_or((
                output.x,
                output.y,
                output.width.max(1),
                output.height.max(1),
            ));
        rows.entry(y)
            .or_default()
            .push((x, width, height, output.name.clone()));
    }

    let widths: Vec<i32> = rows
        .values()
        .map(|row| row.iter().map(|(_, w, _, _)| *w).sum())
        .collect();
    let max_width = widths.iter().copied().max().unwrap_or(0);

    let mut positions = HashMap::new();
    let mut cursor_y = 0;
    for row in rows.values_mut() {
        row.sort_by(|a, b| (a.0, &a.3).cmp(&(b.0, &b.3)));
        let row_width: i32 = row.iter().map(|(_, w, _, _)| *w).sum();
        let row_height = row.iter().map(|(_, _, h, _)| *h).max().unwrap_or(1);
        let mut cursor_x = (max_width - row_width) / 2;
        for (_, width, _, name) in row.iter() {
            positions.insert(name.clone(), (cursor_x, cursor_y));
            cursor_x += width;
        }
        cursor_y += row_height;
    }
    positions
}

/// Apply a set of screen IDs. Everything not selected is turned off and the
/// selected screens are re-packed without gaps, preserving rows.
pub fn apply_targets(all_outputs: &[Output], uuids: &[String]) -> Result<(), String> {
    let resolved = resolve_profile_screens(all_outputs, uuids);
    let selected: HashSet<&str> = resolved.iter().map(String::as_str).collect();
    let connected: Vec<&Output> = all_outputs
        .iter()
        .filter(|o| o.connected && !o.name.is_empty())
        .collect();
    let targets: Vec<&Output> = connected
        .iter()
        .copied()
        .filter(|o| selected.contains(o.uuid.as_str()))
        .collect();

    if targets.is_empty() {
        return Err(lang::strings(lang::current()).empty_profile.to_string());
    }

    let map = load_map();
    let positions = plan_layout(&targets, &map);

    match session::detect() {
        Desktop::Kde => kde::apply_plan(&connected, &targets, &positions, &selected),
        Desktop::Hyprland => hyprland::apply_plan(&connected, &targets, &positions, &selected),
        Desktop::Gnome => gnome::apply_plan(&connected, &targets, &positions, &selected),
        Desktop::Niri => niri::apply_plan(&connected, &targets, &positions, &selected),
        Desktop::Unsupported => {
            Err(lang::strings(lang::current()).unsupported_desktop.to_string())
        }
    }
}

/// Force the compositor to re-apply the current enabled outputs. Disabled
/// screens stay off.
pub fn force_reconfigure(outputs: &[Output]) -> Result<(), String> {
    match session::detect() {
        Desktop::Kde => kde::force_reconfigure(outputs),
        Desktop::Hyprland => hyprland::force_reconfigure(outputs),
        Desktop::Gnome => gnome::force_reconfigure(outputs),
        Desktop::Niri => niri::force_reconfigure(outputs),
        Desktop::Unsupported => {
            Err(lang::strings(lang::current()).unsupported_desktop.to_string())
        }
    }
}

pub fn renumber(outputs: &[Output]) -> Result<MapFile, String> {
    refresh_map(outputs, true)
}

/// Development-only fake setup for working on the UI without a compositor.
#[cfg(debug_assertions)]
fn mock_outputs() -> Vec<Output> {
    vec![
        Output {
            uuid: "1a2b3c4d5e6f708192a3b4c5d6e7f801".to_string(),
            name: "DP-1".to_string(),
            selector: "DP-1".to_string(),
            connected: true,
            enabled: true,
            priority: 1,
            x: 0,
            y: 0,
            width: 2560,
            height: 1440,
            scale: 1.0,
            primary: true,
        },
        Output {
            uuid: "1a2b3c4d5e6f708192a3b4c5d6e7f802".to_string(),
            name: "DP-2".to_string(),
            selector: "DP-2".to_string(),
            connected: true,
            enabled: true,
            priority: 2,
            x: 2560,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
            primary: false,
        },
        Output {
            uuid: "1a2b3c4d5e6f708192a3b4c5d6e7f803".to_string(),
            name: "DP-3".to_string(),
            selector: "DP-3".to_string(),
            connected: true,
            enabled: false,
            priority: 3,
            x: 2560,
            y: 1080,
            width: 1920,
            height: 1080,
            scale: 1.0,
            primary: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(name: &str, uuid: &str, x: i32, y: i32, width: i32, height: i32) -> Output {
        Output {
            uuid: uuid.to_string(),
            name: name.to_string(),
            selector: name.to_string(),
            connected: true,
            enabled: true,
            priority: 99,
            x,
            y,
            width,
            height,
            scale: 1.0,
            primary: false,
        }
    }

    #[test]
    fn main_row_is_numbered_first() {
        let a = output("A", "a", 0, 0, 1920, 1080);
        let b = output("B", "b", 0, 1080, 1920, 1080);
        let c = output("C", "c", 1920, 1080, 1920, 1080);
        let d = output("D", "d", 3840, 1080, 1920, 1080);
        let ordered = order_by_position(&[&a, &b, &c, &d]);
        let names: Vec<&str> = ordered.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["B", "C", "D", "A"]);
    }

    #[test]
    fn plan_keeps_rows_and_removes_gaps() {
        let a = output("A", "a", 0, 0, 1920, 1080);
        let b = output("B", "b", 1920, 0, 1920, 1080);
        let c = output("C", "c", 960, 1080, 1920, 1080);

        let mut map = MapFile::default();
        for o in [&a, &b, &c] {
            map.screens.insert(
                o.uuid.clone(),
                MapScreen {
                    num: 1,
                    name: o.name.clone(),
                    x: o.x,
                    y: o.y,
                    w: o.width,
                    h: o.height,
                    edid: None,
                },
            );
        }

        let all = plan_layout(&[&a, &b, &c], &map);
        assert_eq!(all["A"], (0, 0));
        assert_eq!(all["B"], (1920, 0));
        assert_eq!(all["C"], (960, 1080));

        let subset = plan_layout(&[&b, &c], &map);
        assert_eq!(subset["B"], (0, 0));
        assert_eq!(subset["C"], (0, 1080));
    }

    #[test]
    fn translates_profile_screen_ids_between_backends_by_name_and_edid() {
        let kde = output("TEST-1", "5a17ffe5-df1a-4c10-ba6c-3894ca1eb934", 0, 0, 1920, 1080);
        let other = output("TEST-2", "37c99b30-6f47-42fa-bee2-f25acb3b4e8d", 1920, 0, 1920, 1080);
        let edid = "dda4bbc34cae3b03cc24e39179204ee0";
        let mut map = MapFile::default();
        map.screens.insert(
            kde.uuid.clone(),
            MapScreen {
                num: 1,
                name: "TEST-1".to_string(),
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
                edid: Some(edid.to_string()),
            },
        );
        map.screens.insert(
            edid.to_string(),
            MapScreen {
                num: 1,
                name: "TEST-1".to_string(),
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
                edid: Some(edid.to_string()),
            },
        );
        let translated = translate_profile_screens(
            &[kde.clone(), other.clone()],
            &[edid.to_string()],
            &map,
        );
        assert_eq!(translated, vec![kde.uuid.clone()]);

        let back = translate_profile_screens(
            &[Output {
                uuid: edid.to_string(),
                ..kde.clone()
            }],
            &[kde.uuid.clone()],
            &map,
        );
        assert_eq!(back, vec![edid.to_string()]);

        // Unknown IDs stay in the list so the UI can show them as missing.
        let missing = translate_profile_screens(&[kde], &["missing".to_string()], &map);
        assert_eq!(missing, vec!["missing"]);
    }
}
