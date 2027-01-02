//! Settings the .NET app already saved in `preferences.json`.
//!
//! A packaged run reads that file and writes it back without dropping
//! fields this review does not use. An unpackaged run does not call this.
//! Plugin DLLs in the same folder are not loaded.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::bundle::utc_now;

pub const FILE_NAME: &str = "preferences.json";

#[derive(Clone, Debug, PartialEq)]
pub struct RecentFile {
    pub path: String,
    pub name: String,
    pub last_opened: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SavedView {
    pub title: String,
    pub source: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReviewPrefs {
    pub color_vision: u8,
    pub high_contrast: bool,
    pub text_scale: f32,
    /// 2.0's `Theme` (MAUI `AppTheme`): 0 follows Windows, 1 is Light, 2 is Dark.
    pub theme: u8,
    /// `AnomalyRule`, new in 3.0: 0 is the MAD rule, 1 is the 2.0 3-sigma rule.
    pub anomaly_rule: u8,
    pub recent_limit: usize,
    pub recent: Vec<RecentFile>,
    /// `LastFolder`, new in 3.1: the folder a file dialog was last used in. It lives only here,
    /// never in a bundle or in workbench.json.
    pub last_folder: Option<String>,
    /// `SingleKeyShortcuts`, new in 3.1.2: whether bare 1–6 keys switch Compare views.
    /// When false, Ctrl+1–6 still works (WCAG 2.1.4).
    pub single_key_shortcuts: bool,
}

impl Default for ReviewPrefs {
    fn default() -> Self {
        Self {
            color_vision: 0,
            high_contrast: false,
            text_scale: 1.0,
            theme: 0,
            anomaly_rule: 0,
            recent_limit: 10,
            recent: Vec::new(),
            last_folder: None,
            single_key_shortcuts: true,
        }
    }
}

/// Colors for the two series and the anomaly marks. Hex digits, no leading `#`.
/// The default pair stays the review's own teal and red. A saved color-vision
/// mode replaces that pair. The high-contrast checkbox uses the high-contrast
/// palette when the dropdown is still Default. A named mode wins over the checkbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeriesPalette {
    pub left: &'static str,
    pub right: &'static str,
    pub mark: &'static str,
    pub note: &'static str,
    pub background: &'static str,
    pub label: Option<&'static str>,
}

pub fn series_palette(color_vision: u8, high_contrast: bool) -> SeriesPalette {
    match color_vision {
        1 => palette(
            "0077bb",
            "ee7733",
            "33bbee",
            "12121f",
            "9aa0b4",
            Some("deuteranopia"),
        ),
        2 => palette(
            "0077bb",
            "ddcc77",
            "33bbee",
            "12121f",
            "9aa0b4",
            Some("protanopia"),
        ),
        3 => palette(
            "ee3377",
            "009988",
            "ee7733",
            "12121f",
            "9aa0b4",
            Some("tritanopia"),
        ),
        4 => high_contrast_palette(),
        5 => palette(
            "ffffff",
            "cccccc",
            "888888",
            "000000",
            "9aa0b4",
            Some("monochrome"),
        ),
        0 if high_contrast => high_contrast_palette(),
        _ => palette("4ecdc4", "ff6b6b", "ffd93d", "12121f", "9aa0b4", None),
    }
}

pub fn read(directory: &Path) -> ReviewPrefs {
    let Ok(text) = fs::read_to_string(directory.join(FILE_NAME)) else {
        return ReviewPrefs::default();
    };
    let Ok(Value::Object(map)) = serde_json::from_str(&text) else {
        return ReviewPrefs::default();
    };
    prefs_from(&map)
}

/// Read `preferences.json` as an object, or an empty one when there is no file yet. A file that is
/// not an object is an error, and it is left as it is.
fn read_object(directory: &Path) -> Result<Map<String, Value>, String> {
    if directory.as_os_str().is_empty() {
        return Err("The preferences folder is missing.".to_string());
    }
    let file = directory.join(FILE_NAME);
    if !file.exists() {
        return Ok(Map::new());
    }
    let text = fs::read_to_string(&file)
        .map_err(|error| format!("Could not read preferences. {error}"))?;
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err("preferences.json is not an object. It was left unchanged.".to_string()),
    }
}

/// Write the settings the Settings page owns, under 2.0's key names. Every other key stays.
pub fn write_settings(directory: &Path, settings: &ReviewPrefs) -> Result<(), String> {
    let mut root = read_object(directory)?;
    root.insert("Theme".to_string(), Value::from(settings.theme));
    root.insert(
        "ColorVisionMode".to_string(),
        Value::from(settings.color_vision),
    );
    root.insert(
        "HighContrastMode".to_string(),
        Value::from(settings.high_contrast),
    );
    root.insert(
        "TextScale".to_string(),
        Value::from(f64::from(settings.text_scale.clamp(0.75, 2.0))),
    );
    root.insert(
        "RecentFilesLimit".to_string(),
        Value::from(settings.recent_limit.clamp(1, 40) as u64),
    );
    root.insert(
        "AnomalyRule".to_string(),
        Value::from(settings.anomaly_rule),
    );
    root.insert(
        "SingleKeyShortcuts".to_string(),
        Value::from(settings.single_key_shortcuts),
    );
    write_object(directory, &root)
}

/// Record the folder a file dialog was last used in, as `LastFolder`. Every other key stays.
pub fn remember_folder(directory: &Path, folder: &Path) -> Result<(), String> {
    let mut root = read_object(directory)?;
    root.insert(
        "LastFolder".to_string(),
        Value::from(folder.display().to_string()),
    );
    write_object(directory, &root)
}

/// Where a file dialog starts: the folder used last, else Documents, else the user's profile.
/// Only an absolute folder that exists is used. It is never the working directory, which for
/// the Store package is the system folder.
pub fn start_folder(
    last: Option<&Path>,
    documents: Option<PathBuf>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    last.map(Path::to_path_buf)
        .into_iter()
        .chain(documents)
        .chain(home)
        .find(|folder| folder.is_absolute() && folder.is_dir())
}

/// Empty `RecentFiles`. Every other key stays.
pub fn clear_recent(directory: &Path) -> Result<(), String> {
    let mut root = read_object(directory)?;
    root.insert("RecentFiles".to_string(), Value::Array(Vec::new()));
    write_object(directory, &root)
}

/// Move a file to the front of `RecentFiles`. Every other key stays.
/// A file that is not a JSON object is left on disk.
pub fn remember_file(directory: &Path, path: &str, name: &str) -> Result<(), String> {
    if directory.as_os_str().is_empty() || path.trim().is_empty() {
        return Err("The preferences folder is missing.".to_string());
    }
    let file = directory.join(FILE_NAME);
    let mut root = if file.exists() {
        let text = fs::read_to_string(&file)
            .map_err(|error| format!("Could not read preferences. {error}"))?;
        match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(map)) => map,
            _ => {
                return Err("preferences.json is not an object. It was left unchanged.".to_string())
            }
        }
    } else {
        Map::new()
    };
    let limit = recent_limit(root.get("RecentFilesLimit"));
    let mut files = match root.get("RecentFiles") {
        Some(Value::Array(rows)) => rows.clone(),
        _ => Vec::new(),
    };
    files.retain(|entry| !paths_equal(&entry_str(entry, "Path").unwrap_or_default(), path));
    let display = if name.trim().is_empty() {
        Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("run")
            .to_string()
    } else {
        name.to_string()
    };
    files.insert(
        0,
        serde_json::json!({
            "Path": path,
            "Name": display,
            "LastOpened": utc_now(),
        }),
    );
    files.truncate(limit);
    root.insert("RecentFiles".to_string(), Value::Array(files));
    write_object(directory, &root)
}

/// Saved views in `gallery/`. This review opens `dataSource` when that file
/// is a trace or a training history. It does not restore a geometry viewport.
pub fn saved_views(directory: &Path) -> Vec<SavedView> {
    let folder = directory.join("gallery");
    let Ok(entries) = fs::read_dir(&folder) else {
        return Vec::new();
    };
    let mut views = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let title = string_field(&map, "title").unwrap_or_else(|| "Saved view".to_string());
        let source = map
            .get("state")
            .and_then(Value::as_object)
            .and_then(|state| string_field(state, "dataSource"))
            .filter(|path| !path.trim().is_empty());
        let created = string_field(&map, "createdAt").unwrap_or_default();
        views.push((created, SavedView { title, source }));
    }
    views.sort_by(|left, right| right.0.cmp(&left.0));
    views.into_iter().map(|(_, view)| view).collect()
}

fn prefs_from(map: &Map<String, Value>) -> ReviewPrefs {
    let text_scale = map
        .get("TextScale")
        .and_then(Value::as_f64)
        .filter(|scale| scale.is_finite())
        .map(|scale| scale as f32)
        .unwrap_or(1.0);
    let recent = match map.get("RecentFiles") {
        Some(Value::Array(rows)) => rows
            .iter()
            .filter_map(|entry| {
                let path = entry_str(entry, "Path")?;
                if path.trim().is_empty() {
                    return None;
                }
                let name = entry_str(entry, "Name")
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| {
                        Path::new(&path)
                            .file_stem()
                            .and_then(|stem| stem.to_str())
                            .unwrap_or("run")
                            .to_string()
                    });
                Some(RecentFile {
                    path,
                    name,
                    last_opened: entry_str(entry, "LastOpened").unwrap_or_default(),
                })
            })
            .collect(),
        _ => Vec::new(),
    };
    ReviewPrefs {
        color_vision: json_u8(map.get("ColorVisionMode")).unwrap_or(0),
        high_contrast: map
            .get("HighContrastMode")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        text_scale: text_scale.clamp(0.75, 2.0),
        theme: json_u8(map.get("Theme"))
            .filter(|theme| *theme <= 2)
            .unwrap_or(0),
        anomaly_rule: json_u8(map.get("AnomalyRule"))
            .filter(|rule| *rule <= 1)
            .unwrap_or(0),
        recent_limit: recent_limit(map.get("RecentFilesLimit")),
        recent,
        last_folder: string_field(map, "LastFolder").filter(|folder| !folder.trim().is_empty()),
        single_key_shortcuts: map
            .get("SingleKeyShortcuts")
            .and_then(Value::as_bool)
            .unwrap_or(true),
    }
}

fn recent_limit(value: Option<&Value>) -> usize {
    match json_u8(value) {
        Some(limit) if (1..=40).contains(&limit) => limit as usize,
        _ => 10,
    }
}

fn write_object(directory: &Path, map: &Map<String, Value>) -> Result<(), String> {
    fs::create_dir_all(directory)
        .map_err(|error| format!("Could not create the preferences folder. {error}"))?;
    let mut bytes = serde_json::to_vec_pretty(&Value::Object(map.clone()))
        .map_err(|error| format!("Could not write preferences. {error}"))?;
    bytes.push(b'\n');
    fs::write(directory.join(FILE_NAME), bytes)
        .map_err(|error| format!("Could not write preferences. {error}"))
}

fn entry_str(entry: &Value, key: &str) -> Option<String> {
    entry.as_object().and_then(|map| string_field(map, key))
}

fn string_field(map: &Map<String, Value>, key: &str) -> Option<String> {
    match map.get(key)? {
        Value::String(text) => Some(text.clone()),
        _ => None,
    }
}

fn json_u8(value: Option<&Value>) -> Option<u8> {
    let value = value?;
    value
        .as_u64()
        .and_then(|number| u8::try_from(number).ok())
        .or_else(|| value.as_i64().and_then(|number| u8::try_from(number).ok()))
}

fn paths_equal(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}

fn palette(
    left: &'static str,
    right: &'static str,
    mark: &'static str,
    background: &'static str,
    note: &'static str,
    label: Option<&'static str>,
) -> SeriesPalette {
    SeriesPalette {
        left,
        right,
        mark,
        note,
        background,
        label,
    }
}

fn high_contrast_palette() -> SeriesPalette {
    palette(
        "ffff00",
        "00ffff",
        "ff00ff",
        "000000",
        "ffff00",
        Some("high contrast"),
    )
}
