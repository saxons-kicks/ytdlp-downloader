use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupCategory {
    Videos,
    Audios,
    Temporaries,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupCandidate {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub extension: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupScanResult {
    pub directory: String,
    pub category: CleanupCategory,
    pub files: Vec<CleanupCandidate>,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupDeleteResult {
    pub deleted_count: usize,
    pub freed_bytes: u64,
    pub used_trash: bool,
    pub failed: Vec<String>,
}

fn matches_category(ext: &str, name_lower: &str, category: CleanupCategory) -> bool {
    let is_video = matches!(ext, "mp4" | "webm" | "mkv" | "mov" | "avi" | "flv");
    let is_audio = matches!(ext, "mp3" | "m4a" | "opus" | "flac" | "wav" | "ogg" | "aac");
    let is_temp = matches!(ext, "part" | "ytdl" | "temp")
        || name_lower.contains(".part-frag")
        || (matches!(ext, "mp4" | "webm") && has_ytdlp_fragment_tag(name_lower));

    match category {
        CleanupCategory::Videos => is_video && !is_temp,
        CleanupCategory::Audios => is_audio,
        CleanupCategory::Temporaries => is_temp,
        CleanupCategory::All => is_video || is_audio || is_temp,
    }
}

fn has_ytdlp_fragment_tag(name_lower: &str) -> bool {
    // Matches unmerged fragment files like `test_merge.f401.mp4` or `video.f251.webm`
    let stem = name_lower
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(name_lower);
    if let Some((_, tag)) = stem.rsplit_once('.') {
        if let Some(digits) = tag.strip_prefix('f') {
            return !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit());
        }
    }
    false
}

pub fn scan_cleanup_dir(dir: &Path, category: CleanupCategory) -> Result<CleanupScanResult, String> {
    if !dir.exists() || !dir.is_dir() {
        return Err(format!("A pasta nao existe ou nao e acessivel: {}", dir.display()));
    }

    let entries = fs::read_dir(dir).map_err(|e| format!("Falha ao listar pasta: {e}"))?;
    let mut files = Vec::new();
    let mut total_bytes = 0u64;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let name_lower = name.to_ascii_lowercase();
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();

        if matches_category(&ext, &name_lower, category) {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            total_bytes = total_bytes.saturating_add(size);
            files.push(CleanupCandidate {
                path: path.to_string_lossy().to_string(),
                name,
                size_bytes: size,
                extension: ext,
            });
        }
    }

    files.sort_by_key(|a| std::cmp::Reverse(a.size_bytes));

    Ok(CleanupScanResult {
        directory: dir.to_string_lossy().to_string(),
        category,
        files,
        total_bytes,
    })
}

/// Strips the Windows `\\?\` extended-length verbatim prefix because Windows Shell
/// Recycle Bin APIs (`IFileOperation` / `SHFileOperation` used by `trash`) reject it.
pub fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let s = path.to_string_lossy();
        if let Some(stripped) = s.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{stripped}"));
        }
        if let Some(stripped) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(stripped);
        }
    }
    path.to_path_buf()
}

/// Safely deletes only files strictly inside `allowed_dir`, sending to OS Trash by default.
pub fn execute_cleanup(
    allowed_dir: &Path,
    paths: &[String],
    use_trash: bool,
) -> Result<CleanupDeleteResult, String> {
    let canonical_dir = fs::canonicalize(allowed_dir)
        .map_err(|e| format!("Pasta base invalida para limpeza: {e}"))?;

    let mut deleted_count = 0usize;
    let mut freed_bytes = 0u64;
    let mut failed = Vec::new();

    for raw in paths {
        let candidate = PathBuf::from(raw);
        let canonical = match fs::canonicalize(&candidate) {
            Ok(c) => c,
            Err(_) => {
                failed.push(format!("{raw} (nao encontrado)"));
                continue;
            }
        };

        // Boundary check: never delete anything outside the chosen directory
        if canonical.parent() != Some(canonical_dir.as_path()) || !canonical.is_file() {
            failed.push(format!("{raw} (fora da pasta permitida)"));
            continue;
        }

        let size = fs::metadata(&canonical).map(|m| m.len()).unwrap_or(0);
        let op = if use_trash {
            let trash_target = strip_verbatim_prefix(&canonical);
            trash::delete(&trash_target).map_err(|e| e.to_string())
        } else {
            fs::remove_file(&canonical).map_err(|e| e.to_string())
        };

        match op {
            Ok(()) => {
                deleted_count += 1;
                freed_bytes = freed_bytes.saturating_add(size);
            }
            Err(err) => failed.push(format!("{} ({err})", candidate.display())),
        }
    }

    Ok(CleanupDeleteResult {
        deleted_count,
        freed_bytes,
        used_trash: use_trash,
        failed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn scans_categories_and_detects_orphan_fragments() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("clip.mp4"), b"12345").unwrap();
        fs::write(dir.path().join("song.mp3"), b"123").unwrap();
        fs::write(dir.path().join("broken.mp4.part"), b"1234567").unwrap();
        fs::write(dir.path().join("test_merge.f401.mp4"), b"12345678").unwrap();
        fs::write(dir.path().join("notes.txt"), b"keep me").unwrap();

        let vids = scan_cleanup_dir(dir.path(), CleanupCategory::Videos).unwrap();
        assert_eq!(vids.files.len(), 1);
        assert_eq!(vids.files[0].name, "clip.mp4");

        let temps = scan_cleanup_dir(dir.path(), CleanupCategory::Temporaries).unwrap();
        assert_eq!(temps.files.len(), 2);

        let all = scan_cleanup_dir(dir.path(), CleanupCategory::All).unwrap();
        assert_eq!(all.files.len(), 4);
        assert_eq!(all.total_bytes, 23);
    }

    #[test]
    fn rejects_path_traversal_during_cleanup() {
        let base = tempdir().unwrap();
        let outside = tempdir().unwrap();
        let victim = outside.path().join("important.mp4");
        fs::write(&victim, b"do not delete").unwrap();

        let res = execute_cleanup(base.path(), &[victim.to_string_lossy().to_string()], false).unwrap();
        assert_eq!(res.deleted_count, 0);
        assert_eq!(res.failed.len(), 1);
        assert!(victim.exists());
    }

    #[test]
    fn strips_windows_verbatim_prefix() {
        let p = Path::new(r"\\?\C:\Users\Test\video.mp4");
        let cleaned = strip_verbatim_prefix(p);
        #[cfg(windows)]
        assert_eq!(cleaned, PathBuf::from(r"C:\Users\Test\video.mp4"));
        #[cfg(not(windows))]
        assert_eq!(cleaned, p.to_path_buf());
    }
}
