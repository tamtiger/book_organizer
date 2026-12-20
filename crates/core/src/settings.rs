//! User settings kept in the DB (`settings` table, one JSON value under the key `app`).

use serde::{Deserialize, Serialize};

use crate::keep::{DEFAULT_UNCATEGORIZED_FOLDERS, KeepRules};
use crate::similar::Params;
use crate::store::{Result, Store};

fn default_uncategorized_folders() -> Vec<String> {
    DEFAULT_UNCATEGORIZED_FOLDERS.iter().map(|s| s.to_string()).collect()
}

fn default_prefer_scan_names() -> bool {
    true
}

fn default_skip_project_folders() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub preferred_roots: Vec<String>,
    pub format_order: Vec<String>,
    pub name_threshold: f64,
    pub size_pct: f64,
    pub max_block: usize,
    /// Confidence at or above which a topic suggestion is `high`.
    pub threshold_high: f64,
    /// Confidence at or above which a topic suggestion is `medium`; below it goes to the review queue.
    pub threshold_low: f64,
    /// Default folder the organised library is moved into (absolute path); empty = not chosen yet.
    pub dest_root: String,
    /// Minutes between automatic re-scans of the last scanned folders; 0 = off.
    pub watch_minutes: u32,
    /// File extensions (lower case, no dot) the scanner indexes; anything else is ignored.
    pub scan_extensions: Vec<String>,
    /// Folder names treated as not yet categorised when choosing which copy to keep.
    #[serde(default = "default_uncategorized_folders")]
    pub uncategorized_folders: Vec<String>,
    /// Prefer file names carrying a scan marker when choosing which copy to keep.
    #[serde(default = "default_prefer_scan_names")]
    pub prefer_scan_names: bool,
    /// Automatically skip directories that look like programming projects while scanning.
    #[serde(default = "default_skip_project_folders")]
    pub skip_project_folders: bool,
    /// Extra folder names always treated as project folders while scanning.
    #[serde(default)]
    pub project_folders: Vec<String>,
}

/// Formats indexed by default (books only; `txt` and `docx` are opt-in).
pub const DEFAULT_SCAN_EXTENSIONS: [&str; 6] = ["pdf", "epub", "mobi", "azw3", "djvu", "chm"];

/// Trims, drops a leading dot, lower-cases and removes duplicates (first occurrence wins).
pub fn normalize_extensions(list: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in list {
        let e = e.trim().trim_start_matches('.').to_lowercase();
        if !out.contains(&e) {
            out.push(e);
        }
    }
    out
}

impl Default for Settings {
    fn default() -> Self {
        let (r, p) = (KeepRules::default(), Params::default());
        Settings {
            preferred_roots: r.preferred_roots,
            format_order: r.format_order,
            name_threshold: p.name_threshold,
            size_pct: p.size_pct,
            max_block: p.max_block,
            threshold_high: 0.8,
            threshold_low: 0.5,
            dest_root: String::new(),
            watch_minutes: 0,
            scan_extensions: DEFAULT_SCAN_EXTENSIONS.iter().map(|e| e.to_string()).collect(),
            uncategorized_folders: r.uncategorized_folders,
            prefer_scan_names: r.prefer_scan_names,
            skip_project_folders: true,
            project_folders: Vec::new(),
        }
    }
}

/// Small named values kept beside the settings (reviewed scan run, last scanned folders...).
/// `Ok(None)` only when the key is absent; a database error is an error (a busy database must not
/// look like a missing value).
pub fn kv_get(store: &Store, key: &str) -> Result<Option<String>> {
    use rusqlite::OptionalExtension;
    Ok(store
        .conn()
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
        .optional()?)
}

pub fn kv_set(store: &Store, key: &str, value: &str) -> Result<()> {
    store.conn().execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [key, value],
    )?;
    Ok(())
}

impl Settings {
    pub fn keep_rules(&self) -> KeepRules {
        KeepRules {
            preferred_roots: self.preferred_roots.clone(),
            format_order: self.format_order.iter().map(|e| e.to_lowercase()).collect(),
            uncategorized_folders: self.uncategorized_folders.clone(),
            prefer_scan_names: self.prefer_scan_names,
        }
    }

    pub fn params(&self) -> Params {
        Params {
            name_threshold: self.name_threshold,
            size_pct: self.size_pct,
            max_block: self.max_block,
        }
    }

    /// `Err` carries a Vietnamese message without paths.
    pub fn validate(&self) -> std::result::Result<(), String> {
        if !(0.5..=1.0).contains(&self.name_threshold) || self.name_threshold.is_nan() {
            return Err("Ngưỡng giống tên phải từ 0,5 đến 1.".into());
        }
        if !(0.0..=50.0).contains(&self.size_pct) || self.size_pct.is_nan() {
            return Err("Ngưỡng chênh dung lượng phải từ 0 đến 50%.".into());
        }
        if !(10..=5000).contains(&self.max_block) {
            return Err("Giới hạn khối phải từ 10 đến 5000.".into());
        }
        let ok = |v: f64| v > 0.0 && v <= 1.0;
        if !(ok(self.threshold_high) && ok(self.threshold_low) && self.threshold_low <= self.threshold_high) {
            return Err("Ngưỡng tin cậy phải trong khoảng (0; 1] và ngưỡng thấp không lớn hơn ngưỡng cao.".into());
        }
        if self.watch_minutes != 0 && !(5..=1440).contains(&self.watch_minutes) {
            return Err("Chu kỳ theo dõi phải là 0 (tắt) hoặc từ 5 đến 1440 phút.".into());
        }
        let d = self.dest_root.trim();
        if !d.is_empty() && (!std::path::Path::new(d).is_absolute() || d.starts_with(r"\\?\")) {
            return Err("Thư mục đích phải là đường dẫn đầy đủ (ví dụ D:\\Sách).".into());
        }
        if self.preferred_roots.len() > 50
            || self
                .preferred_roots
                .iter()
                .any(|r| r.trim().is_empty() || r.len() > 500)
        {
            return Err("Danh sách thư mục ưu tiên không hợp lệ (tối đa 50 mục, không để trống).".into());
        }
        if self.format_order.len() > 30
            || self
                .format_order
                .iter()
                .any(|e| e.is_empty() || e.len() > 8 || !e.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            return Err("Thứ tự định dạng chỉ gồm phần mở rộng (chữ và số, tối đa 8 ký tự).".into());
        }
        if self.scan_extensions.is_empty()
            || self.scan_extensions.len() > 30
            || self
                .scan_extensions
                .iter()
                .any(|e| e.is_empty() || e.len() > 8 || !e.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            return Err("Danh sách định dạng cần quét không được để trống, tối đa 30 mục, mỗi mục chỉ gồm chữ và số (tối đa 8 ký tự).".into());
        }
        if self.uncategorized_folders.len() > 100
            || self.uncategorized_folders.iter().any(|f| {
                let t = f.trim();
                t.is_empty() || t.chars().count() > 80 || t.contains(['\\', '/'])
            })
        {
            return Err("Danh sách thư mục chưa phân loại tối đa 100 mục, mỗi mục là tên thư mục (1-80 ký tự, không chứa \\ hoặc /).".into());
        }
        if self.project_folders.len() > 100
            || self.project_folders.iter().any(|f| {
                let t = f.trim();
                t.is_empty() || t.chars().count() > 80 || t.contains(['\\', '/'])
            })
        {
            return Err(
                "Danh sách thư mục dự án tối đa 100 mục, mỗi mục là tên thư mục (1-80 ký tự, không chứa \\ hoặc /)."
                    .into(),
            );
        }
        Ok(())
    }

    pub fn load(store: &Store) -> Result<Settings> {
        let v: Option<String> = store
            .conn()
            .query_row("SELECT value FROM settings WHERE key = 'app'", [], |r| r.get(0))
            .ok();
        // a corrupt or older value falls back to defaults rather than blocking the app
        Ok(v.and_then(|s| serde_json::from_str(&s).ok())
            .filter(|s: &Settings| s.validate().is_ok())
            .unwrap_or_default())
    }

    pub fn save(&self, store: &Store) -> Result<()> {
        let json = serde_json::to_string(self).expect("settings serialise");
        store.conn().execute(
            "INSERT INTO settings (key, value) VALUES ('app', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [json],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_without_new_fields_use_defaults() {
        let old = r#"{
            "preferredRoots": [], "formatOrder": ["epub", "pdf", "mobi"],
            "nameThreshold": 0.85, "sizePct": 2, "maxBlock": 300,
            "thresholdHigh": 0.8, "thresholdLow": 0.5, "destRoot": "",
            "watchMinutes": 0, "scanExtensions": ["pdf"]
        }"#;
        let s: Settings = serde_json::from_str(old).unwrap();
        assert_eq!(s.uncategorized_folders, Settings::default().uncategorized_folders);
        assert!(s.prefer_scan_names);
        assert!(s.skip_project_folders);
        assert!(s.project_folders.is_empty());
    }
}
