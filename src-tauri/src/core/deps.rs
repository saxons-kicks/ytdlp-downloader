use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde::{Deserialize, Serialize};

use super::config::app_data_dir;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn configure_std_command(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

pub fn configure_tokio_command(cmd: &mut tokio::process::Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

pub fn managed_bin_dir() -> PathBuf {
    app_data_dir().join("bin")
}

pub fn ytdlp_binary_name() -> &'static str {
    if cfg!(windows) {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    }
}

/// Resolves yt-dlp in priority order:
/// 1) App-managed bin dir (`%APPDATA%/ytdlp-downloader/bin/yt-dlp.exe`)
/// 2) Current working directory / executable directory
/// 3) System PATH (`which`)
pub fn resolve_ytdlp() -> Option<PathBuf> {
    let bin_name = ytdlp_binary_name();
    let managed = managed_bin_dir().join(bin_name);
    if managed.is_file() {
        return Some(managed);
    }

    if let Ok(Some(dir)) = std::env::current_exe().map(|p| p.parent().map(|d| d.to_path_buf())) {
        let beside = dir.join(bin_name);
        if beside.is_file() {
            return Some(beside);
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        let local = cwd.join(bin_name);
        if local.is_file() {
            return Some(local);
        }
    }

    which::which("yt-dlp").ok()
}

pub fn resolve_ffmpeg() -> Option<PathBuf> {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let managed = managed_bin_dir().join(name);
    if managed.is_file() {
        return Some(managed);
    }

    if let Ok(found) = which::which("ffmpeg") {
        return Some(found);
    }

    #[cfg(windows)]
    {
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            let winget_link = PathBuf::from(local_app)
                .join("Microsoft")
                .join("WinGet")
                .join("Links")
                .join("ffmpeg.exe");
            if winget_link.is_file() {
                return Some(winget_link);
            }
        }
    }

    None
}

pub fn resolve_ffprobe() -> Option<PathBuf> {
    let name = if cfg!(windows) { "ffprobe.exe" } else { "ffprobe" };
    let managed = managed_bin_dir().join(name);
    if managed.is_file() {
        return Some(managed);
    }

    if let Ok(found) = which::which("ffprobe") {
        return Some(found);
    }

    if let Some(ff) = resolve_ffmpeg() {
        if let Some(parent) = ff.parent() {
            let sibling = parent.join(name);
            if sibling.is_file() {
                return Some(sibling);
            }
        }
    }

    None
}

pub fn resolve_js_runtime() -> Option<(String, PathBuf)> {
    for candidate in ["deno", "node", "bun"] {
        if let Ok(path) = which::which(candidate) {
            return Some((candidate.to_string(), path));
        }
    }
    None
}

pub fn read_tool_version(bin: &PathBuf, flag: &str) -> Option<String> {
    let mut cmd = Command::new(bin);
    configure_std_command(&mut cmd);
    let out = cmd.arg(flag).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().next().map(|l| l.trim().to_string()).filter(|s| !s.is_empty())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionMessage {
    pub ok: bool,
    pub message: String,
    pub path: Option<String>,
}

/// Downloads latest official yt-dlp binary into the app-managed bin directory (no shell curl required).
pub async fn install_or_update_ytdlp() -> Result<ActionMessage, String> {
    let url = if cfg!(windows) {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos"
    } else {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp"
    };

    let dir = managed_bin_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Falha ao criar pasta de binarios: {e}"))?;
    let target = dir.join(ytdlp_binary_name());
    let temp = dir.join(format!("{}.downloading", ytdlp_binary_name()));

    let client = reqwest::Client::builder()
        .user_agent("PulseDL/2.0")
        .build()
        .map_err(|e| format!("Falha ao criar cliente HTTP: {e}"))?;

    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Falha ao baixar yt-dlp: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub retornou status HTTP {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Falha ao ler download do yt-dlp: {e}"))?;

    if bytes.len() < 100_000 {
        return Err("Arquivo baixado parece invalido (muito pequeno).".into());
    }

    fs::write(&temp, &bytes).map_err(|e| format!("Falha ao salvar yt-dlp temporario: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o755);
        fs::set_permissions(&temp, perms).map_err(|e| format!("Falha ao aplicar chmod +x: {e}"))?;
    }

    if target.exists() {
        let _ = fs::remove_file(&target);
    }
    fs::rename(&temp, &target).map_err(|e| format!("Falha ao substituir yt-dlp: {e}"))?;

    let ver = read_tool_version(&target, "--version").unwrap_or_else(|| "instalado".into());
    Ok(ActionMessage {
        ok: true,
        message: format!("yt-dlp atualizado com sucesso ({ver})."),
        path: Some(target.to_string_lossy().to_string()),
    })
}

/// Attempts platform-appropriate FFmpeg installation (WinGet on Windows, Brew on macOS, distro PM on Linux).
pub async fn install_ffmpeg_platform() -> Result<ActionMessage, String> {
    #[cfg(windows)]
    {
        if which::which("winget").is_err() {
            return Err("WinGet nao encontrado. Instale o FFmpeg manualmente ou via Microsoft Store (App Installer).".into());
        }
        let mut cmd = tokio::process::Command::new("winget");
        configure_tokio_command(&mut cmd);
        let status = cmd
            .args([
                "install",
                "--id=Gyan.FFmpeg",
                "-e",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ])
            .status()
            .await
            .map_err(|e| format!("Falha ao acionar WinGet: {e}"))?;

        if status.success() {
            let path = resolve_ffmpeg().map(|p| p.to_string_lossy().to_string());
            Ok(ActionMessage {
                ok: true,
                message: "FFmpeg instalado via WinGet.".into(),
                path,
            })
        } else {
            Err("WinGet encerrou sem concluir a instalacao do FFmpeg. Verifique se ja esta instalado ou aceite o prompt do sistema.".into())
        }
    }

    #[cfg(target_os = "macos")]
    {
        if which::which("brew").is_err() {
            return Err("Homebrew nao encontrado. Instale em https://brew.sh e rode `brew install ffmpeg`.".into());
        }
        let status = tokio::process::Command::new("brew")
            .args(["install", "ffmpeg"])
            .status()
            .await
            .map_err(|e| format!("Falha ao executar brew: {e}"))?;
        if status.success() {
            Ok(ActionMessage {
                ok: true,
                message: "FFmpeg instalado via Homebrew.".into(),
                path: resolve_ffmpeg().map(|p| p.to_string_lossy().to_string()),
            })
        } else {
            Err("Homebrew retornou erro ao instalar FFmpeg.".into())
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let hint = if which::which("apt-get").is_ok() {
            "sudo apt-get update && sudo apt-get install -y ffmpeg"
        } else if which::which("dnf").is_ok() {
            "sudo dnf install -y ffmpeg"
        } else if which::which("pacman").is_ok() {
            "sudo pacman -Sy --noconfirm ffmpeg"
        } else if which::which("zypper").is_ok() {
            "sudo zypper install -y ffmpeg"
        } else {
            "Instale o pacote `ffmpeg` pelo gerenciador da sua distribuicao."
        };
        Err(format!("No Linux a instalacao do sistema exige privilegios de administrador. Execute no terminal: {hint}"))
    }
}
