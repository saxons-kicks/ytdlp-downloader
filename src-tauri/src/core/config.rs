use std::fs;
use std::path::{Path, PathBuf};

use directories::{ProjectDirs, UserDirs};
use serde::{Deserialize, Serialize};
use url::Url;

use super::presets::{
    AudioFormat, ContainerMode, CookiesBrowser, FilenameTemplatePreset, FolderOrganization, PlaylistMode, PresetId,
    ResolutionCap, UserPreset,
};

fn default_true() -> bool {
    true
}

fn default_sponsor_categories() -> Vec<String> {
    vec![
        "sponsor".into(),
        "intro".into(),
        "outro".into(),
        "selfpromo".into(),
        "interaction".into(),
    ]
}

fn default_rate_limit() -> String {
    String::new()
}

fn default_language() -> String {
    "en".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub output_dir: String,
    pub recent_dirs: Vec<String>,
    pub default_preset: PresetId,
    pub container_mode: ContainerMode,
    pub resolution: ResolutionCap,
    pub audio_format: AudioFormat,
    pub sponsor_block: bool,
    #[serde(default = "default_sponsor_categories")]
    pub sponsor_block_categories: Vec<String>,
    pub subtitles: bool,
    pub auto_subtitles: bool,
    #[serde(default)]
    pub keep_external_srt: bool,
    pub subtitle_langs: String,
    pub embed_metadata: bool,
    pub playlist_mode: PlaylistMode,
    pub playlist_subfolder: bool,
    pub use_download_archive: bool,
    pub cookies_browser: CookiesBrowser,
    pub clipboard_radar: bool,
    pub radar_auto_queue: bool,
    pub max_concurrent_downloads: u8,
    pub theme: String,
    #[serde(default = "default_language")]
    pub language: String,
    pub restrict_filenames: bool,
    #[serde(default)]
    pub filename_template: FilenameTemplatePreset,
    #[serde(default)]
    pub custom_filename_template: String,
    #[serde(default)]
    pub folder_organization: FolderOrganization,
    #[serde(default = "default_rate_limit")]
    pub rate_limit: String,
    #[serde(default)]
    pub proxy_url: String,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default)]
    pub open_folder_on_complete: bool,
    #[serde(default = "default_true")]
    pub sound_on_complete: bool,
    #[serde(default)]
    pub user_presets: Vec<UserPreset>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let default_dir = UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .or_else(|| UserDirs::new().map(|u| u.home_dir().join("Downloads")))
            .unwrap_or_else(|| PathBuf::from("."));

        let dir_str = default_dir.to_string_lossy().to_string();
        Self {
            output_dir: dir_str.clone(),
            recent_dirs: vec![dir_str],
            default_preset: PresetId::Whatsapp,
            container_mode: ContainerMode::Mp4Compatible,
            resolution: ResolutionCap::Fhd1080,
            audio_format: AudioFormat::Mp3,
            sponsor_block: false,
            sponsor_block_categories: default_sponsor_categories(),
            subtitles: false,
            auto_subtitles: false,
            keep_external_srt: false,
            subtitle_langs: "pt,en.*".to_string(),
            embed_metadata: true,
            playlist_mode: PlaylistMode::Ask,
            playlist_subfolder: true,
            use_download_archive: false,
            cookies_browser: CookiesBrowser::None,
            clipboard_radar: false,
            radar_auto_queue: false,
            max_concurrent_downloads: 2,
            theme: "dark".to_string(),
            language: "en".to_string(),
            restrict_filenames: true,
            filename_template: FilenameTemplatePreset::UploaderTitle,
            custom_filename_template: String::new(),
            folder_organization: FolderOrganization::Flat,
            rate_limit: String::new(),
            proxy_url: String::new(),
            close_to_tray: false,
            open_folder_on_complete: false,
            sound_on_complete: true,
            user_presets: Vec::new(),
        }
    }
}

const VALID_SPONSOR_CATS: &[&str] = &[
    "sponsor",
    "intro",
    "outro",
    "selfpromo",
    "preview",
    "filler",
    "interaction",
    "music_offtopic",
];

pub fn sanitize_rate_limit(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_uppercase();
    if trimmed.is_empty() {
        return String::new();
    }
    let valid = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'K' | 'M' | 'G'));
    if valid && trimmed.chars().any(|c| c.is_ascii_digit()) {
        trimmed
    } else {
        String::new()
    }
}

pub fn sanitize_proxy_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    match Url::parse(trimmed) {
        Ok(u) if matches!(u.scheme(), "http" | "https" | "socks5" | "socks5h" | "socks4") => {
            u.to_string()
        }
        _ => String::new(),
    }
}

pub fn sanitize_custom_template(raw: &str) -> String {
    // Disallow path traversal or directory separators in custom filename template
    raw.trim()
        .replace("..", "")
        .replace(['/', '\\'], "_")
        .chars()
        .take(180)
        .collect()
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        self.max_concurrent_downloads = self.max_concurrent_downloads.clamp(1, 5);
        if !matches!(self.theme.as_str(), "light" | "dark" | "midnight") {
            self.theme = "dark".to_string();
        }
        if !matches!(self.language.as_str(), "en" | "pt-BR") {
            self.language = if self.language.to_ascii_lowercase().starts_with("pt") {
                "pt-BR".to_string()
            } else {
                "en".to_string()
            };
        }
        let cleaned_langs: String = self
            .subtitle_langs
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ',' | '.' | '*' | '-' | '_'))
            .collect();
        self.subtitle_langs = if cleaned_langs.is_empty() {
            "pt,en.*".to_string()
        } else {
            cleaned_langs
        };

        self.sponsor_block_categories
            .retain(|c| VALID_SPONSOR_CATS.contains(&c.as_str()));
        if self.sponsor_block_categories.is_empty() {
            self.sponsor_block_categories = default_sponsor_categories();
        }

        self.rate_limit = sanitize_rate_limit(&self.rate_limit);
        self.proxy_url = sanitize_proxy_url(&self.proxy_url);
        self.custom_filename_template = sanitize_custom_template(&self.custom_filename_template);
        self.user_presets.truncate(20);

        let out = self.output_dir.trim().to_string();
        if !out.is_empty() {
            self.output_dir = out.clone();
            self.push_recent_dir(&out);
        }
    }

    pub fn push_recent_dir(&mut self, dir: &str) {
        let trimmed = dir.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_dirs.retain(|d| !d.eq_ignore_ascii_case(trimmed));
        self.recent_dirs.insert(0, trimmed.to_string());
        self.recent_dirs.truncate(5);
    }
}

pub fn app_data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "saxons", "ytdlp-downloader") {
        proj.config_dir().to_path_buf()
    } else {
        PathBuf::from(".ytdlp-downloader")
    }
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn archive_file_path() -> PathBuf {
    app_data_dir().join("download-archive.txt")
}

pub fn load_config_from(path: &Path) -> AppConfig {
    match fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<AppConfig>(&raw) {
            Ok(mut cfg) => {
                cfg.sanitize();
                cfg
            }
            Err(_) => AppConfig::default(),
        },
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config_to(path: &Path, config: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Falha ao criar diretorio de config: {e}"))?;
    }
    let mut normalized = config.clone();
    normalized.sanitize();
    let content =
        serde_json::to_string_pretty(&normalized).map_err(|e| format!("Falha ao serializar config: {e}"))?;
    fs::write(path, content).map_err(|e| format!("Falha ao salvar config: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn config_roundtrip_and_recent_dirs_limit() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut cfg = AppConfig {
            max_concurrent_downloads: 99,
            theme: "neon".into(),
            subtitle_langs: "pt,en.*; rm -rf /".into(),
            rate_limit: "5m".into(),
            proxy_url: "socks5://127.0.0.1:9050".into(),
            custom_filename_template: "../../evil/%(title)s.%(ext)s".into(),
            ..Default::default()
        };
        for i in 0..8 {
            cfg.push_recent_dir(&format!("C:\\Downloads\\Folder{i}"));
        }
        save_config_to(&path, &cfg).unwrap();
        let loaded = load_config_from(&path);
        assert_eq!(loaded.max_concurrent_downloads, 5);
        assert_eq!(loaded.theme, "dark");
        assert!(!loaded.subtitle_langs.contains(';'));
        assert_eq!(loaded.rate_limit, "5M");
        assert_eq!(loaded.proxy_url, "socks5://127.0.0.1:9050");
        assert!(!loaded.custom_filename_template.contains(".."));
        assert!(!loaded.custom_filename_template.contains('/'));
        assert_eq!(loaded.recent_dirs.len(), 5);
    }

    #[test]
    fn rejects_invalid_proxy_and_rate_limit() {
        assert_eq!(sanitize_proxy_url("file:///etc/passwd"), "");
        assert_eq!(sanitize_proxy_url("http://proxy.local:8080"), "http://proxy.local:8080/");
        assert_eq!(sanitize_rate_limit("5M; whoami"), "");
        assert_eq!(sanitize_rate_limit("2.5M"), "2.5M");
    }

    #[test]
    fn accepts_midnight_theme_and_filters_sponsor_cats() {
        let mut cfg = AppConfig {
            theme: "midnight".into(),
            language: "pt".into(),
            sponsor_block_categories: vec!["sponsor".into(), "bogus_cat".into()],
            ..Default::default()
        };
        cfg.sanitize();
        assert_eq!(cfg.theme, "midnight");
        assert_eq!(cfg.language, "pt-BR");
        assert_eq!(cfg.sponsor_block_categories, vec!["sponsor".to_string()]);

        cfg.language = "fr".into();
        cfg.sanitize();
        assert_eq!(cfg.language, "en");
    }
}
