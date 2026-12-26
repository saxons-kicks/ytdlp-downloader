use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::config::app_data_dir;
use super::presets::PresetId;
use super::url::Platform;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub uploader: String,
    pub platform: Platform,
    pub platform_label: String,
    pub preset: PresetId,
    pub output_dir: String,
    pub file_path: Option<String>,
    pub file_size_bytes: Option<u64>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub is_playlist: bool,
}

impl HistoryEntry {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        url: String,
        title: String,
        uploader: String,
        platform: Platform,
        preset: PresetId,
        output_dir: String,
        file_path: Option<String>,
        status: String,
        is_playlist: bool,
    ) -> Self {
        let file_size_bytes = file_path
            .as_deref()
            .and_then(|p| fs::metadata(p).ok().map(|m| m.len()));
        Self {
            id: Uuid::new_v4().to_string(),
            url,
            title,
            uploader,
            platform,
            platform_label: platform.label().to_string(),
            preset,
            output_dir,
            file_path,
            file_size_bytes,
            status,
            created_at: Utc::now(),
            is_playlist,
        }
    }
}

pub fn history_file_path() -> PathBuf {
    app_data_dir().join("history.json")
}

pub fn load_history_from(path: &Path) -> Vec<HistoryEntry> {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<Vec<HistoryEntry>>(&raw).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

pub fn save_history_to(path: &Path, entries: &[HistoryEntry]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Falha ao criar pasta de historico: {e}"))?;
    }
    let content =
        serde_json::to_string_pretty(entries).map_err(|e| format!("Falha ao serializar historico: {e}"))?;
    fs::write(path, content).map_err(|e| format!("Falha ao gravar historico: {e}"))
}

pub fn append_history_to(path: &Path, entry: HistoryEntry) -> Result<Vec<HistoryEntry>, String> {
    let mut list = load_history_from(path);
    list.insert(0, entry);
    list.truncate(500);
    save_history_to(path, &list)?;
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn appends_and_persists_history_newest_first() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("history.json");
        let e1 = HistoryEntry::new(
            "https://youtu.be/1".into(),
            "Primeiro".into(),
            "Canal A".into(),
            Platform::Youtube,
            PresetId::Whatsapp,
            dir.path().to_string_lossy().to_string(),
            None,
            "completed".into(),
            false,
        );
        let e2 = HistoryEntry::new(
            "https://youtu.be/2".into(),
            "Segundo".into(),
            "Canal B".into(),
            Platform::Youtube,
            PresetId::Music,
            dir.path().to_string_lossy().to_string(),
            None,
            "completed".into(),
            false,
        );
        append_history_to(&path, e1).unwrap();
        let list = append_history_to(&path, e2).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].title, "Segundo");
        assert_eq!(list[1].title, "Primeiro");
    }
}
