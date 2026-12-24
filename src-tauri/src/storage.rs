use crate::models::{EqCategory, EqPreset, EQ_BANDS_HZ, EQ_EXTENDED_RANGE_DB};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPrefs {
    pub current_gains: Vec<f32>,
    pub active_preset_id: Option<String>,
    pub custom_presets: Vec<EqPreset>,
    pub live_apply: bool,
    pub extended_range: bool,
    pub auto_poll: bool,
    pub minimize_to_tray: bool,
    pub language: String,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            current_gains: vec![0.0; 10],
            active_preset_id: Some("music_flat".to_string()),
            custom_presets: Vec::new(),
            live_apply: true,
            extended_range: false,
            auto_poll: true,
            minimize_to_tray: true,
            language: "en".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebControlPayload {
    #[serde(default)]
    pub current: Option<Vec<f32>>,
    #[serde(default)]
    pub presets: BTreeMap<String, Vec<f32>>,
    #[serde(default = "default_bands")]
    pub bands: Vec<u32>,
}

fn default_bands() -> Vec<u32> {
    EQ_BANDS_HZ.to_vec()
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSummary {
    pub imported_count: usize,
    pub imported_current: Option<Vec<f32>>,
    pub error: Option<String>,
}

pub struct PresetStore {
    path: PathBuf,
}

impl PresetStore {
    pub fn default_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("hyperx-control").join("prefs.json")
    }

    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> AppPrefs {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return AppPrefs::default();
        };
        let mut prefs: AppPrefs = serde_json::from_str(&text).unwrap_or_default();
        prefs.current_gains = normalize_gains(&prefs.current_gains);
        prefs
    }

    pub fn save(&self, prefs: &AppPrefs) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut normalized = prefs.clone();
        normalized.current_gains = normalize_gains(&normalized.current_gains);
        if let Ok(json) = serde_json::to_string_pretty(&normalized) {
            let _ = fs::write(&self.path, json);
        }
    }

    pub fn save_custom_preset(&self, prefs: &mut AppPrefs, name: &str, gains: &[f32]) -> EqPreset {
        let trimmed = name.trim();
        let base = if trimmed.is_empty() { "Custom EQ" } else { trimmed };
        let taken: HashSet<String> = prefs.custom_presets.iter().map(|p| p.name.clone()).collect();
        let final_name = disambiguate(base, &taken);
        let id = format!(
            "custom_{}_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            prefs.custom_presets.len()
        );
        let preset = EqPreset {
            id: id.clone(),
            name: final_name,
            category: EqCategory::Custom,
            gains: normalize_gains(gains),
            is_built_in: false,
        };
        prefs.current_gains = preset.gains.clone();
        prefs.active_preset_id = Some(id);
        prefs.custom_presets.push(preset.clone());
        self.save(prefs);
        preset
    }

    pub fn rename_custom_preset(&self, prefs: &mut AppPrefs, id: &str, new_name: &str) {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return;
        }
        let taken: HashSet<String> = prefs
            .custom_presets
            .iter()
            .filter(|p| p.id != id)
            .map(|p| p.name.clone())
            .collect();
        let unique = disambiguate(trimmed, &taken);
        for p in &mut prefs.custom_presets {
            if p.id == id {
                p.name = unique.clone();
                break;
            }
        }
        self.save(prefs);
    }

    pub fn overwrite_custom_preset(&self, prefs: &mut AppPrefs, id: &str, gains: &[f32]) {
        let norm = normalize_gains(gains);
        for p in &mut prefs.custom_presets {
            if p.id == id {
                p.gains = norm.clone();
                prefs.current_gains = norm.clone();
                prefs.active_preset_id = Some(id.to_string());
                break;
            }
        }
        self.save(prefs);
    }

    pub fn delete_custom_preset(&self, prefs: &mut AppPrefs, id: &str) {
        prefs.custom_presets.retain(|p| p.id != id);
        if prefs.active_preset_id.as_deref() == Some(id) {
            prefs.active_preset_id = None;
        }
        self.save(prefs);
    }

    pub fn export_web_control_json(prefs: &AppPrefs) -> String {
        let mut presets = BTreeMap::new();
        for p in &prefs.custom_presets {
            presets.insert(p.name.clone(), normalize_gains(&p.gains));
        }
        let payload = WebControlPayload {
            current: Some(normalize_gains(&prefs.current_gains)),
            presets,
            bands: EQ_BANDS_HZ.to_vec(),
        };
        serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn import_web_control_json(&self, prefs: &mut AppPrefs, raw_json: &str) -> ImportSummary {
        let payload: WebControlPayload = match serde_json::from_str(raw_json) {
            Ok(p) => p,
            Err(e) => {
                return ImportSummary {
                    imported_count: 0,
                    imported_current: None,
                    error: Some(e.to_string()),
                };
            }
        };

        let mut used: HashSet<String> = prefs.custom_presets.iter().map(|p| p.name.clone()).collect();
        let mut count = 0usize;

        for (raw_name, raw_bands) in payload.presets {
            let clean_name = raw_name.trim();
            if clean_name.is_empty() {
                continue;
            }
            let Some(valid) = validate_ten_bands(&raw_bands) else {
                continue;
            };
            let final_name = disambiguate(clean_name, &used);
            used.insert(final_name.clone());
            let id = format!(
                "custom_imp_{}_{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0),
                count
            );
            prefs.custom_presets.push(EqPreset {
                id,
                name: final_name,
                category: EqCategory::Custom,
                gains: valid,
                is_built_in: false,
            });
            count += 1;
        }

        let imported_current = payload.current.as_deref().and_then(validate_ten_bands);
        if let Some(ref cur) = imported_current {
            prefs.current_gains = cur.clone();
            prefs.active_preset_id = None;
        }
        self.save(prefs);

        ImportSummary {
            imported_count: count,
            imported_current,
            error: None,
        }
    }
}

fn disambiguate(base: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(base) {
        return base.to_string();
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{base} ({n})");
        if !taken.contains(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

fn clamp_round(v: f32) -> f32 {
    if !v.is_finite() {
        return 0.0;
    }
    let c = v.clamp(-EQ_EXTENDED_RANGE_DB, EQ_EXTENDED_RANGE_DB);
    (c * 10.0).round() / 10.0
}

pub fn normalize_gains(gains: &[f32]) -> Vec<f32> {
    (0..10)
        .map(|i| clamp_round(*gains.get(i).unwrap_or(&0.0)))
        .collect()
}

fn validate_ten_bands(bands: &[f32]) -> Option<Vec<f32>> {
    if bands.len() != 10 || bands.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some(bands.iter().copied().map(clamp_round).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(name: &str) -> PresetStore {
        let p = std::env::temp_dir().join(format!(
            "hyperx_control_test_{}_{}.json",
            name,
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        PresetStore::new(p)
    }

    #[test]
    fn custom_preset_crud_persists_round_trip() {
        let store = temp_store("crud");
        let mut prefs = AppPrefs::default();
        let created = store.save_custom_preset(&mut prefs, "My FPS", &[1.0; 10]);

        let reloaded = store.load();
        assert_eq!(reloaded.custom_presets.len(), 1);
        assert_eq!(reloaded.custom_presets[0].name, "My FPS");

        store.rename_custom_preset(&mut prefs, &created.id, "CS2 Pro");
        assert_eq!(store.load().custom_presets[0].name, "CS2 Pro");

        store.overwrite_custom_preset(&mut prefs, &created.id, &[2.5; 10]);
        assert_eq!(store.load().custom_presets[0].gains[0], 2.5);

        store.delete_custom_preset(&mut prefs, &created.id);
        assert!(store.load().custom_presets.is_empty());
        let _ = fs::remove_file(store.path());
    }

    #[test]
    fn export_and_import_web_control_json_handles_collisions_and_clamping() {
        let store = temp_store("json");
        let mut prefs = AppPrefs::default();
        store.save_custom_preset(&mut prefs, "My EQ", &[0.0; 10]);

        let exported = PresetStore::export_web_control_json(&prefs);
        let val: serde_json::Value = serde_json::from_str(&exported).unwrap();
        assert_eq!(val["bands"].as_array().unwrap().len(), 10);
        assert_eq!(val["current"].as_array().unwrap().len(), 10);
        assert!(val["presets"]["My EQ"].is_array());

        let incoming = r#"{
            "current": [20, -25, 0, 1, 2, 3, 4, 5, 6, 7],
            "presets": {
                "My EQ": [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
                "Night": [14, -14, 0, 0, 0, 0, 0, 0, 0, 0],
                "BadShort": [1, 2, 3]
            },
            "bands": [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
        }"#;
        let summary = store.import_web_control_json(&mut prefs, incoming);
        assert!(summary.error.is_none());
        assert_eq!(summary.imported_count, 2);
        let names: Vec<_> = prefs.custom_presets.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"My EQ"));
        assert!(names.contains(&"My EQ (2)"));
        assert!(names.contains(&"Night"));

        let night = prefs.custom_presets.iter().find(|p| p.name == "Night").unwrap();
        assert_eq!(night.gains[0], 12.0);
        assert_eq!(night.gains[1], -12.0);
        assert_eq!(summary.imported_current.unwrap()[0], 12.0);

        let bad = store.import_web_control_json(&mut prefs, "{not json");
        assert!(bad.error.is_some());
        assert_eq!(prefs.custom_presets.len(), 3);
        let _ = fs::remove_file(store.path());
    }
}
