use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sysinfo::Disks;

use super::deps::{read_tool_version, resolve_ffmpeg, resolve_ffprobe, resolve_js_runtime, resolve_ytdlp};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolHealth {
    pub name: String,
    pub found: bool,
    pub version: Option<String>,
    pub path: Option<String>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorReport {
    pub ytdlp: ToolHealth,
    pub ffmpeg: ToolHealth,
    pub ffprobe: ToolHealth,
    pub js_runtime: ToolHealth,
    pub output_dir_writable: bool,
    pub output_dir: String,
    pub free_disk_bytes: Option<u64>,
    pub os_label: String,
}

fn check_dir_writable(dir: &Path) -> bool {
    if !dir.exists() && fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe_file = dir.join(".pulsedl_write_check.tmp");
    match fs::write(&probe_file, b"ok") {
        Ok(()) => {
            let _ = fs::remove_file(&probe_file);
            true
        }
        Err(_) => false,
    }
}

fn find_free_disk_bytes(target: &Path) -> Option<u64> {
    let disks = Disks::new_with_refreshed_list();
    let canonical = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let target_str = canonical.to_string_lossy().to_ascii_lowercase();
    let stripped = target_str.strip_prefix(r"\\?\").unwrap_or(&target_str);

    disks
        .list()
        .iter()
        .filter(|d| {
            let mount = d.mount_point().to_string_lossy().to_ascii_lowercase();
            !mount.is_empty() && stripped.starts_with(&mount)
        })
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| d.available_space())
}

pub fn run_doctor(output_dir: &str) -> DoctorReport {
    let ytdlp = match resolve_ytdlp() {
        Some(p) => ToolHealth {
            name: "yt-dlp".into(),
            found: true,
            version: read_tool_version(&p, "--version"),
            path: Some(p.to_string_lossy().to_string()),
            note: "Motor principal de extracao e download.".into(),
        },
        None => ToolHealth {
            name: "yt-dlp".into(),
            found: false,
            version: None,
            path: None,
            note: "Nao encontrado. Clique em 'Instalar/Atualizar yt-dlp'.".into(),
        },
    };

    let ffmpeg = match resolve_ffmpeg() {
        Some(p) => ToolHealth {
            name: "FFmpeg".into(),
            found: true,
            version: read_tool_version(&p, "-version"),
            path: Some(p.to_string_lossy().to_string()),
            note: "Necessario para MP4 H.264, MP3, capas, recorte e GIFs.".into(),
        },
        None => ToolHealth {
            name: "FFmpeg".into(),
            found: false,
            version: None,
            path: None,
            note: "Ausente. Sem FFmpeg, muxing de alta qualidade e audio ficam limitados.".into(),
        },
    };

    let ffprobe = match resolve_ffprobe() {
        Some(p) => ToolHealth {
            name: "FFprobe".into(),
            found: true,
            version: read_tool_version(&p, "-version"),
            path: Some(p.to_string_lossy().to_string()),
            note: "Inspecao de streams e metadados de midia.".into(),
        },
        None => ToolHealth {
            name: "FFprobe".into(),
            found: false,
            version: None,
            path: None,
            note: "Instalado junto com o pacote FFmpeg.".into(),
        },
    };

    let js_runtime = match resolve_js_runtime() {
        Some((name, p)) => ToolHealth {
            name: format!("JS Runtime ({name})"),
            found: true,
            version: read_tool_version(&p, "--version"),
            path: Some(p.to_string_lossy().to_string()),
            note: "Auxilia o yt-dlp em desafios de extracao do YouTube.".into(),
        },
        None => ToolHealth {
            name: "JS Runtime (Deno/Node)".into(),
            found: false,
            version: None,
            path: None,
            note: "Opcional, mas recomendado para desafios recentes do YouTube.".into(),
        },
    };

    let out_path = Path::new(output_dir);
    let output_dir_writable = check_dir_writable(out_path);
    let free_disk_bytes = find_free_disk_bytes(out_path);

    DoctorReport {
        ytdlp,
        ffmpeg,
        ffprobe,
        js_runtime,
        output_dir_writable,
        output_dir: output_dir.to_string(),
        free_disk_bytes,
        os_label: format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn doctor_checks_writable_dir_and_disk_space() {
        let dir = tempdir().unwrap();
        let report = run_doctor(&dir.path().to_string_lossy());
        assert!(report.output_dir_writable);
        assert!(report.free_disk_bytes.unwrap_or(0) > 0);
        assert!(!report.os_label.is_empty());
    }
}
