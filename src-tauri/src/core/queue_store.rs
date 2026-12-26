use std::fs;
use std::path::{Path, PathBuf};

use super::config::app_data_dir;
use super::queue::{DownloadJob, JobStatus};

pub fn queue_file_path() -> PathBuf {
    app_data_dir().join("queue.json")
}

/// Loads persisted queue jobs, converting any previously-running jobs into `Paused`
/// so partial `.part` downloads can be resumed cleanly with `--continue`.
pub fn load_queue_from(path: &Path) -> Vec<DownloadJob> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut jobs = serde_json::from_str::<Vec<DownloadJob>>(&raw).unwrap_or_default();
    for job in &mut jobs {
        if matches!(
            job.status,
            JobStatus::Queued | JobStatus::Downloading | JobStatus::PostProcessing
        ) {
            job.status = JobStatus::Paused;
            job.phase_label = "Pausado (pronto para retomar)".into();
            job.speed.clear();
            job.eta.clear();
        }
    }
    jobs.truncate(150);
    jobs
}

pub fn save_queue_to(path: &Path, jobs: &[DownloadJob]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Falha ao criar pasta da fila: {e}"))?;
    }
    let slice = if jobs.len() > 150 { &jobs[..150] } else { jobs };
    let content =
        serde_json::to_string_pretty(slice).map_err(|e| format!("Falha ao serializar fila: {e}"))?;
    fs::write(path, content).map_err(|e| format!("Falha ao salvar fila: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::args::{ClipSpec, DownloadRequest};
    use crate::core::presets::{
        AudioFormat, ContainerMode, CookiesBrowser, FilenameTemplatePreset, FolderOrganization, PlaylistMode,
        PresetId, ResolutionCap,
    };
    use crate::core::url::Platform;
    use chrono::Utc;
    use tempfile::tempdir;

    #[test]
    fn converts_inflight_jobs_to_paused_on_reload() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("queue.json");
        let req = DownloadRequest {
            url: "https://youtu.be/abc".into(),
            output_dir: dir.path().to_string_lossy().to_string(),
            preset: PresetId::Whatsapp,
            container_mode: ContainerMode::Mp4Compatible,
            resolution: ResolutionCap::Hd720,
            audio_format: AudioFormat::Mp3,
            playlist_mode: PlaylistMode::SingleOnly,
            playlist_items: None,
            playlist_subfolder: true,
            sponsor_block: false,
            sponsor_block_categories: vec![],
            subtitles: false,
            auto_subtitles: false,
            keep_external_srt: false,
            subtitle_langs: "pt,en.*".into(),
            embed_metadata: true,
            use_download_archive: false,
            cookies_browser: CookiesBrowser::None,
            restrict_filenames: true,
            filename_template: FilenameTemplatePreset::UploaderTitle,
            custom_filename_template: String::new(),
            folder_organization: FolderOrganization::Flat,
            rate_limit: String::new(),
            proxy_url: String::new(),
            format_id_override: None,
            thumbnail_only: false,
            clip: ClipSpec::default(),
        };
        let job = DownloadJob {
            id: "j1".into(),
            url: req.url.clone(),
            title: "Teste".into(),
            uploader: "Canal".into(),
            thumbnail: None,
            platform: Platform::Youtube,
            platform_label: "YouTube".into(),
            preset: PresetId::Whatsapp,
            output_dir: req.output_dir.clone(),
            status: JobStatus::Downloading,
            phase_label: "Baixando 42.0%".into(),
            percent: 42.0,
            speed: "3MiB/s".into(),
            eta: "00:10".into(),
            downloaded: "10MiB".into(),
            total: "24MiB".into(),
            final_file: None,
            error: None,
            created_at: Utc::now(),
            request: req,
        };
        save_queue_to(&path, &[job]).unwrap();
        let restored = load_queue_from(&path);
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].status, JobStatus::Paused);
        assert!(restored[0].speed.is_empty());
    }
}
