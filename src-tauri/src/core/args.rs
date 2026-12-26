use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};

use super::config::{sanitize_custom_template, sanitize_proxy_url, sanitize_rate_limit};
use super::presets::{
    builtin_presets, AudioFormat, ContainerMode, CookiesBrowser, FilenameTemplatePreset, FolderOrganization,
    PlaylistMode, PresetId, ResolutionCap,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipSpec {
    pub enabled: bool,
    pub start_time: String,
    pub end_time: String,
    pub split_chapters: bool,
    pub export_gif: bool,
    pub gif_fps: u8,
    pub gif_width: u16,
}

impl Default for ClipSpec {
    fn default() -> Self {
        Self {
            enabled: false,
            start_time: String::new(),
            end_time: String::new(),
            split_chapters: false,
            export_gif: false,
            gif_fps: 12,
            gif_width: 480,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRequest {
    pub url: String,
    pub output_dir: String,
    pub preset: PresetId,
    pub container_mode: ContainerMode,
    pub resolution: ResolutionCap,
    pub audio_format: AudioFormat,
    pub playlist_mode: PlaylistMode,
    pub playlist_items: Option<String>,
    pub playlist_subfolder: bool,
    pub sponsor_block: bool,
    #[serde(default)]
    pub sponsor_block_categories: Vec<String>,
    pub subtitles: bool,
    pub auto_subtitles: bool,
    #[serde(default)]
    pub keep_external_srt: bool,
    pub subtitle_langs: String,
    pub embed_metadata: bool,
    pub use_download_archive: bool,
    pub cookies_browser: CookiesBrowser,
    pub restrict_filenames: bool,
    #[serde(default)]
    pub filename_template: FilenameTemplatePreset,
    #[serde(default)]
    pub custom_filename_template: String,
    #[serde(default)]
    pub folder_organization: FolderOrganization,
    #[serde(default)]
    pub rate_limit: String,
    #[serde(default)]
    pub proxy_url: String,
    #[serde(default)]
    pub format_id_override: Option<String>,
    #[serde(default)]
    pub thumbnail_only: bool,
    pub clip: ClipSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProgressSnapshot {
    pub percent: f32,
    pub speed: String,
    pub eta: String,
    pub downloaded: String,
    pub total: String,
}

/// Validates timestamp format `SS`, `MM:SS`, `HH:MM:SS` (optionally with `.ms`).
pub fn is_valid_timestamp(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return false;
    }
    let re = Regex::new(r"^(\d{1,2}:)?(\d{1,2}:)?\d{1,2}(\.\d{1,3})?$").unwrap();
    re.is_match(trimmed)
}

/// Validates playlist item selection expression like `1-5`, `1,3,5-8`, `2:10`.
pub fn is_valid_playlist_items(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return false;
    }
    let re = Regex::new(r"^[0-9,\-:]+$").unwrap();
    re.is_match(trimmed)
}

/// Validates a custom yt-dlp format ID override like `137+140`, `251`, `bv*+ba`.
pub fn is_valid_format_id(input: &str) -> bool {
    let trimmed = input.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 40
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_' | '.'))
}

pub fn build_format_selector(mode: ContainerMode, resolution: ResolutionCap, has_ffmpeg: bool) -> String {
    let height_filter = resolution
        .max_height()
        .map(|h| format!("[height<={h}]"))
        .unwrap_or_default();

    match mode {
        ContainerMode::Mp4Compatible => {
            if has_ffmpeg {
                format!(
                    "bv*{height_filter}[vcodec^=avc1]+ba[acodec^=mp4a]/b{height_filter}[ext=mp4]/bv*{height_filter}+ba/b{height_filter}/b"
                )
            } else {
                format!("b{height_filter}[ext=mp4]/b{height_filter}/best")
            }
        }
        ContainerMode::MkvOriginal => {
            if has_ffmpeg {
                format!("bv*{height_filter}+ba/b{height_filter}/best")
            } else {
                format!("b{height_filter}/best")
            }
        }
        ContainerMode::AudioOnly => "bestaudio/best".to_string(),
        ContainerMode::VideoOnly => format!("bv*{height_filter}/bestvideo"),
    }
}

pub fn append_ejs_args(args: &mut Vec<String>, js_runtime: Option<&(String, PathBuf)>) {
    args.push("--remote-components".into());
    args.push("ejs:github".into());
    if let Some((name, path)) = js_runtime {
        args.push("--js-runtimes".into());
        args.push(format!("{name}:{}", path.display()));
    }
}

pub fn build_ytdlp_args(
    req: &DownloadRequest,
    ffmpeg_path: Option<&Path>,
    archive_path: Option<&Path>,
    js_runtime: Option<&(String, PathBuf)>,
) -> Result<Vec<String>, String> {
    let has_ffmpeg = ffmpeg_path.is_some();

    // Resolve preset overrides when not Custom
    let preset_def = builtin_presets().into_iter().find(|p| p.id == req.preset);
    let (mode, res, audio_fmt, normalize_audio, square_thumb, embed_meta, embed_subs, use_archive) =
        match (req.preset, preset_def) {
            (PresetId::Custom, _) | (_, None) => (
                req.container_mode,
                req.resolution,
                req.audio_format,
                false,
                false,
                req.embed_metadata,
                req.subtitles,
                req.use_download_archive,
            ),
            (_, Some(p)) => (
                p.container_mode,
                p.resolution,
                p.audio_format,
                p.normalize_audio,
                p.square_thumbnail,
                req.embed_metadata || p.embed_metadata,
                req.subtitles || p.embed_subs,
                req.use_download_archive || p.use_archive,
            ),
        };

    let mut args: Vec<String> = Vec::new();

    // Enable EJS challenge solver + detected JS runtime (Node/Deno/Bun) to prevent YouTube HTTP 403
    append_ejs_args(&mut args, js_runtime);

    // Always support resuming partial `.part` downloads cleanly
    args.push("--continue".into());
    args.push("--newline".into());
    args.push("--progress-template".into());
    args.push(
        "download:PULSEDL_PROG|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s|%(progress._downloaded_bytes_str)s|%(progress._total_bytes_estimate_str,progress._total_bytes_str)s"
            .into(),
    );

    // Optional bandwidth rate limit & proxy
    let rate = sanitize_rate_limit(&req.rate_limit);
    if !rate.is_empty() {
        args.push("--limit-rate".into());
        args.push(rate);
    }
    let proxy = sanitize_proxy_url(&req.proxy_url);
    if !proxy.is_empty() {
        args.push("--proxy".into());
        args.push(proxy);
    }

    // Standalone high-res thumbnail download mode
    if req.thumbnail_only {
        args.push("--skip-download".into());
        args.push("--write-thumbnail".into());
        if has_ffmpeg {
            args.push("--convert-thumbnails".into());
            args.push("jpg".into());
        }
        args.push("--no-playlist".into());
    } else {
        // Format selection (or explicit format ID from Format Inspector)
        if let Some(custom_id) = req.format_id_override.as_deref() {
            let trimmed = custom_id.trim();
            if !trimmed.is_empty() {
                if !is_valid_format_id(trimmed) {
                    return Err("ID de formato invalido.".into());
                }
                args.push("-f".into());
                args.push(trimmed.to_string());
            } else {
                let fmt = build_format_selector(mode, res, has_ffmpeg);
                args.push("-f".into());
                args.push(fmt);
            }
        } else {
            let fmt = build_format_selector(mode, res, has_ffmpeg);
            args.push("-f".into());
            args.push(fmt);
        }

        match mode {
            ContainerMode::Mp4Compatible => {
                if has_ffmpeg {
                    if req.format_id_override.as_deref().unwrap_or("").trim().is_empty() {
                        args.push("-S".into());
                        args.push("ext:mp4:m4a,vcodec:h264,acodec:m4a".into());
                    }
                    args.push("--merge-output-format".into());
                    args.push("mp4".into());
                }
            }
            ContainerMode::MkvOriginal => {
                if has_ffmpeg {
                    args.push("--merge-output-format".into());
                    args.push("mkv".into());
                }
            }
            ContainerMode::AudioOnly => {
                if has_ffmpeg {
                    args.push("--extract-audio".into());
                    args.push("--audio-format".into());
                    args.push(audio_fmt.as_ytdlp_str().into());
                    args.push("--audio-quality".into());
                    args.push("0".into());
                    if normalize_audio {
                        args.push("--postprocessor-args".into());
                        args.push("ExtractAudio:-af loudnorm".into());
                    }
                }
            }
            ContainerMode::VideoOnly => {}
        }

        // Playlist control
        match req.playlist_mode {
            PlaylistMode::FullPlaylist => {
                args.push("--yes-playlist".into());
                if let Some(items) = req.playlist_items.as_deref() {
                    let trimmed = items.trim();
                    if !trimmed.is_empty() {
                        if !is_valid_playlist_items(trimmed) {
                            return Err("Intervalo de playlist invalido. Use exemplos como 1-5 ou 1,3,7.".into());
                        }
                        args.push("--playlist-items".into());
                        args.push(trimmed.to_string());
                    }
                }
            }
            PlaylistMode::SingleOnly | PlaylistMode::Ask => {
                args.push("--no-playlist".into());
            }
        }

        // SponsorBlock (granular categories or `all`)
        if req.sponsor_block {
            args.push("--sponsorblock-remove".into());
            let cats: Vec<&str> = req
                .sponsor_block_categories
                .iter()
                .map(|s| s.as_str())
                .filter(|s| !s.is_empty())
                .collect();
            if cats.is_empty() {
                args.push("all".into());
            } else {
                args.push(cats.join(","));
            }
        }

        // Subtitles + optional external .srt
        if embed_subs && mode != ContainerMode::AudioOnly {
            args.push("--write-subs".into());
            if req.auto_subtitles {
                args.push("--write-auto-subs".into());
            }
            if req.keep_external_srt && has_ffmpeg {
                args.push("--convert-subs".into());
                args.push("srt".into());
            } else if has_ffmpeg {
                args.push("--embed-subs".into());
            }
            let langs = req.subtitle_langs.trim();
            args.push("--sub-langs".into());
            args.push(if langs.is_empty() { "pt,en.*".into() } else { langs.into() });
        }

        // Metadata & Thumbnail
        if embed_meta {
            args.push("--add-metadata".into());
            args.push("--embed-chapters".into());
            if has_ffmpeg && mode != ContainerMode::VideoOnly {
                args.push("--embed-thumbnail".into());
                args.push("--convert-thumbnails".into());
                args.push("jpg".into());
                if square_thumb {
                    args.push("--ppa".into());
                    args.push("ThumbnailsConvertor+ffmpeg_o:-vf crop=min(iw\\,ih):min(iw\\,ih)".into());
                }
            }
        }

        // Download archive anti-duplication
        if use_archive {
            if let Some(arch) = archive_path {
                args.push("--download-archive".into());
                args.push(arch.to_string_lossy().to_string());
            }
        }

        // Clipping / Chapters
        if req.clip.enabled {
            let start = req.clip.start_time.trim();
            let end = req.clip.end_time.trim();
            if !start.is_empty() || !end.is_empty() {
                if !start.is_empty() && !is_valid_timestamp(start) {
                    return Err("Tempo inicial invalido. Use formato MM:SS ou HH:MM:SS.".into());
                }
                if !end.is_empty() && !is_valid_timestamp(end) {
                    return Err("Tempo final invalido. Use formato MM:SS ou HH:MM:SS.".into());
                }
                let s = if start.is_empty() { "00:00" } else { start };
                let e = if end.is_empty() { "inf" } else { end };
                args.push("--download-sections".into());
                args.push(format!("*{s}-{e}"));
                if has_ffmpeg {
                    args.push("--force-keyframes-at-cuts".into());
                }
            }
        }
        if req.clip.split_chapters && has_ffmpeg {
            args.push("--split-chapters".into());
        }
    }

    // Browser cookies
    if let Some(browser) = req.cookies_browser.as_ytdlp_arg() {
        args.push("--cookies-from-browser".into());
        args.push(browser.into());
    }

    // FFmpeg location
    if let Some(ff) = ffmpeg_path {
        args.push("--ffmpeg-location".into());
        args.push(ff.to_string_lossy().to_string());
    }

    if req.restrict_filenames {
        args.push("--restrict-filenames".into());
    }

    // Print final filepath so history & "Open File" / GIF post-processing know exact path
    if !req.thumbnail_only {
        args.push("--print".into());
        args.push("after_move:PULSEDL_FILE|%(filepath)s".into());
    }

    // Output path template with folder organization & filename template
    let mut base = PathBuf::from(&req.output_dir);
    match req.folder_organization {
        FolderOrganization::Flat => {}
        FolderOrganization::ByPlatform => base.push("%(extractor_key,extractor)s"),
        FolderOrganization::ByChannel => base.push("%(uploader,channel,extractor)s"),
    }

    let cleaned_custom = sanitize_custom_template(&req.custom_filename_template);
    let file_tpl = req.filename_template.as_ytdlp_template(&cleaned_custom);

    let template_path = if !req.thumbnail_only
        && req.playlist_mode == PlaylistMode::FullPlaylist
        && req.playlist_subfolder
    {
        base.join("%(playlist_title,playlist_id)s")
            .join(format!("%(playlist_index&{{}} - |)s{file_tpl}"))
    } else {
        base.join(file_tpl)
    };

    args.push("-o".into());
    args.push(template_path.to_string_lossy().to_string());

    // End of options delimiter prevents URLs starting with '-' from being parsed as flags
    args.push("--".into());
    args.push(req.url.clone());

    Ok(args)
}

/// Builds FFmpeg palette-optimized GIF export arguments from a downloaded media file.
pub fn build_gif_ffmpeg_args(input: &Path, output: &Path, fps: u8, width: u16) -> Vec<String> {
    let clamped_fps = fps.clamp(5, 30);
    let clamped_width = width.clamp(240, 1280);
    let filter = format!(
        "fps={clamped_fps},scale={clamped_width}:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse"
    );
    vec![
        "-y".into(),
        "-i".into(),
        input.to_string_lossy().to_string(),
        "-vf".into(),
        filter,
        "-loop".into(),
        "0".into(),
        output.to_string_lossy().to_string(),
    ]
}

pub fn parse_progress_line(line: &str) -> Option<ProgressSnapshot> {
    let rest = line.trim().strip_prefix("PULSEDL_PROG|")?;
    let parts: Vec<&str> = rest.split('|').collect();
    if parts.len() < 5 {
        return None;
    }
    let pct_str = parts[0].trim().trim_end_matches('%');
    let percent = pct_str.parse::<f32>().ok().unwrap_or(0.0).clamp(0.0, 100.0);
    Some(ProgressSnapshot {
        percent,
        speed: parts[1].trim().to_string(),
        eta: parts[2].trim().to_string(),
        downloaded: parts[3].trim().to_string(),
        total: parts[4].trim().to_string(),
    })
}

pub fn parse_final_file_line(line: &str) -> Option<String> {
    line.trim()
        .strip_prefix("PULSEDL_FILE|")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "NA")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample_req() -> DownloadRequest {
        DownloadRequest {
            url: "https://www.youtube.com/watch?v=abc&list=PL999".into(),
            output_dir: "C:\\Downloads".into(),
            preset: PresetId::Custom,
            container_mode: ContainerMode::Mp4Compatible,
            resolution: ResolutionCap::Fhd1080,
            audio_format: AudioFormat::Mp3,
            playlist_mode: PlaylistMode::SingleOnly,
            playlist_items: None,
            playlist_subfolder: true,
            sponsor_block: true,
            sponsor_block_categories: vec!["sponsor".into(), "intro".into()],
            subtitles: true,
            auto_subtitles: true,
            keep_external_srt: false,
            subtitle_langs: "pt,en.*".into(),
            embed_metadata: true,
            use_download_archive: true,
            cookies_browser: CookiesBrowser::Chrome,
            restrict_filenames: true,
            filename_template: FilenameTemplatePreset::UploaderTitle,
            custom_filename_template: String::new(),
            folder_organization: FolderOrganization::Flat,
            rate_limit: String::new(),
            proxy_url: String::new(),
            format_id_override: None,
            thumbnail_only: false,
            clip: ClipSpec::default(),
        }
    }

    #[test]
    fn builds_whatsapp_preset_args() {
        let mut req = sample_req();
        req.preset = PresetId::Whatsapp;
        let ff = PathBuf::from("C:\\Tools\\ffmpeg.exe");
        let js = ("node".to_string(), PathBuf::from("C:\\Program Files\\nodejs\\node.exe"));
        let args = build_ytdlp_args(&req, Some(&ff), None, Some(&js)).unwrap();
        assert!(args.contains(&"--continue".to_string()));
        assert!(args.contains(&"--merge-output-format".to_string()));
        assert!(args.contains(&"mp4".to_string()));
        assert!(args.contains(&"--remote-components".to_string()));
        assert!(args.contains(&"ejs:github".to_string()));
        assert!(args.contains(&"--js-runtimes".to_string()));
        assert!(args.contains(&"node:C:\\Program Files\\nodejs\\node.exe".to_string()));
        assert!(args.iter().any(|a| a.contains("[height<=720]")));
        assert_eq!(args.last().unwrap(), &req.url);
    }

    #[test]
    fn builds_music_preset_with_loudnorm_and_square_thumb() {
        let mut req = sample_req();
        req.preset = PresetId::Music;
        let ff = PathBuf::from("C:\\Tools\\ffmpeg.exe");
        let args = build_ytdlp_args(&req, Some(&ff), None, None).unwrap();
        assert!(args.contains(&"--extract-audio".to_string()));
        assert!(args.contains(&"ExtractAudio:-af loudnorm".to_string()));
        assert!(args.contains(&"--convert-thumbnails".to_string()));
        assert!(args.iter().any(|a| a.contains("crop=min(iw\\,ih):min(iw\\,ih)")));
    }

    #[test]
    fn builds_archive_preset_with_mkv_and_download_archive() {
        let mut req = sample_req();
        req.preset = PresetId::Archive;
        let ff = PathBuf::from("C:\\Tools\\ffmpeg.exe");
        let arch = PathBuf::from("C:\\AppData\\archive.txt");
        let args = build_ytdlp_args(&req, Some(&ff), Some(&arch), None).unwrap();
        assert!(args.contains(&"mkv".to_string()));
        assert!(args.contains(&"--download-archive".to_string()));
        assert!(args.contains(&arch.to_string_lossy().to_string()));
    }

    #[test]
    fn supports_rate_limit_proxy_granular_sponsor_and_org_folders() {
        let mut req = sample_req();
        req.rate_limit = "5M".into();
        req.proxy_url = "http://127.0.0.1:8080".into();
        req.folder_organization = FolderOrganization::ByPlatform;
        req.filename_template = FilenameTemplatePreset::DateUploaderTitle;
        req.keep_external_srt = true;
        let ff = PathBuf::from("ffmpeg");
        let args = build_ytdlp_args(&req, Some(&ff), None, None).unwrap();
        assert!(args.contains(&"--limit-rate".to_string()));
        assert!(args.contains(&"5M".to_string()));
        assert!(args.contains(&"--proxy".to_string()));
        assert!(args.contains(&"sponsor,intro".to_string()));
        assert!(args.contains(&"--convert-subs".to_string()));
        assert!(args.contains(&"srt".to_string()));
        assert!(args.iter().any(|a| a.contains("%(extractor_key,extractor)s")));
        assert!(args.iter().any(|a| a.contains("%(upload_date>%Y-%m-%d")));
    }

    #[test]
    fn supports_thumbnail_only_and_format_override() {
        let mut req = sample_req();
        req.thumbnail_only = true;
        let ff = PathBuf::from("ffmpeg");
        let args = build_ytdlp_args(&req, Some(&ff), None, None).unwrap();
        assert!(args.contains(&"--skip-download".to_string()));
        assert!(args.contains(&"--write-thumbnail".to_string()));

        req.thumbnail_only = false;
        req.format_id_override = Some("137+140".into());
        let args2 = build_ytdlp_args(&req, Some(&ff), None, None).unwrap();
        assert!(args2.contains(&"137+140".to_string()));

        req.format_id_override = Some("137; rm -rf".into());
        assert!(build_ytdlp_args(&req, Some(&ff), None, None).is_err());
    }

    #[test]
    fn builds_clip_and_playlist_items_and_rejects_bad_input() {
        let mut req = sample_req();
        req.playlist_mode = PlaylistMode::FullPlaylist;
        req.playlist_items = Some("1-3,7".into());
        req.clip.enabled = true;
        req.clip.start_time = "01:15".into();
        req.clip.end_time = "02:30".into();
        req.clip.split_chapters = true;
        let ff = PathBuf::from("ffmpeg");
        let args = build_ytdlp_args(&req, Some(&ff), None, None).unwrap();
        assert!(args.contains(&"--yes-playlist".to_string()));
        assert!(args.contains(&"1-3,7".to_string()));
        assert!(args.contains(&"*01:15-02:30".to_string()));
        assert!(args.contains(&"--split-chapters".to_string()));

        req.clip.start_time = "not-a-time".into();
        assert!(build_ytdlp_args(&req, Some(&ff), None, None).is_err());

        req.clip.start_time = "00:10".into();
        req.playlist_items = Some("1; whoami".into());
        assert!(build_ytdlp_args(&req, Some(&ff), None, None).is_err());
    }

    #[test]
    fn parses_structured_progress_and_file_lines() {
        let p = parse_progress_line("PULSEDL_PROG| 45.2%| 4.20MiB/s|00:12|12.5MiB|27.8MiB").unwrap();
        assert!((p.percent - 45.2).abs() < 0.01);
        assert_eq!(p.speed, "4.20MiB/s");
        assert_eq!(p.eta, "00:12");

        let f = parse_final_file_line("PULSEDL_FILE|C:\\Downloads\\video.mp4").unwrap();
        assert_eq!(f, "C:\\Downloads\\video.mp4");
        assert!(parse_final_file_line("PULSEDL_FILE|NA").is_none());
    }

    #[test]
    fn clamps_gif_export_parameters() {
        let args = build_gif_ffmpeg_args(Path::new("a.mp4"), Path::new("a.gif"), 120, 9999);
        assert!(args.iter().any(|a| a.contains("fps=30,scale=1280")));
    }
}
