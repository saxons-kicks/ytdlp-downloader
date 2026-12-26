use std::collections::BTreeSet;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::args::append_ejs_args;
use super::config::sanitize_proxy_url;
use super::deps::{configure_tokio_command, resolve_js_runtime, resolve_ytdlp};
use super::errors::diagnose_ytdlp_error;
use super::presets::CookiesBrowser;
use super::url::{analyze_url, Platform};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterInfo {
    pub title: String,
    pub start_time: f64,
    pub end_time: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntryPreview {
    pub index: usize,
    pub title: String,
    pub duration: Option<f64>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatStreamInfo {
    pub format_id: String,
    pub ext: String,
    pub resolution: String,
    pub fps: Option<u32>,
    pub vcodec: String,
    pub acodec: String,
    pub filesize: Option<u64>,
    pub tbr: Option<u32>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPreview {
    pub url: String,
    pub title: String,
    pub uploader: String,
    pub platform: Platform,
    pub platform_label: String,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
    pub is_playlist: bool,
    pub playlist_count: usize,
    pub playlist_entries: Vec<PlaylistEntryPreview>,
    pub available_heights: Vec<u32>,
    pub formats: Vec<FormatStreamInfo>,
    pub chapters: Vec<ChapterInfo>,
    pub filesize_estimate: Option<u64>,
}

pub async fn probe_media(
    raw_url: &str,
    cookies: CookiesBrowser,
    proxy_url: &str,
) -> Result<MediaPreview, String> {
    let analyzed = analyze_url(raw_url)?;
    let ytdlp = resolve_ytdlp()
        .ok_or_else(|| "yt-dlp nao encontrado. Instale na aba 'Doctor & Deps'.".to_string())?;

    let mut cmd = tokio::process::Command::new(&ytdlp);
    configure_tokio_command(&mut cmd);
    let mut probe_args: Vec<String> = vec![
        "--dump-single-json".into(),
        "--flat-playlist".into(),
        "--playlist-end".into(),
        "25".into(),
        "--no-warnings".into(),
        "--skip-download".into(),
    ];
    let js_runtime = resolve_js_runtime();
    append_ejs_args(&mut probe_args, js_runtime.as_ref());
    let clean_proxy = sanitize_proxy_url(proxy_url);
    if !clean_proxy.is_empty() {
        probe_args.push("--proxy".into());
        probe_args.push(clean_proxy);
    }
    cmd.args(&probe_args);

    if let Some(browser) = cookies.as_ytdlp_arg() {
        cmd.args(["--cookies-from-browser", browser]);
    }
    cmd.args(["--", &analyzed.normalized]);

    let output = tokio::time::timeout(Duration::from_secs(30), cmd.output())
        .await
        .map_err(|_| "Tempo limite excedido ao consultar informacoes do link (30s).".to_string())?
        .map_err(|e| format!("Falha ao executar yt-dlp: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let friendly = diagnose_ytdlp_error(&stderr);
        return Err(format!("{} — {} ({})", friendly.title, friendly.message, friendly.suggestion));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Value = serde_json::from_str(stdout.trim())
        .map_err(|e| format!("Nao foi possivel interpretar os metadados retornados: {e}"))?;

    Ok(parse_probe_json(&json, &analyzed.normalized, analyzed.platform, analyzed.is_playlist))
}

pub fn parse_probe_json(
    json: &Value,
    normalized_url: &str,
    platform: Platform,
    url_hint_playlist: bool,
) -> MediaPreview {
    let title = json
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("Midia sem titulo")
        .to_string();

    let uploader = json
        .get("uploader")
        .or_else(|| json.get("channel"))
        .or_else(|| json.get("creator"))
        .or_else(|| json.get("extractor_key"))
        .and_then(Value::as_str)
        .unwrap_or(platform.label())
        .to_string();

    let thumbnail = json
        .get("thumbnail")
        .and_then(Value::as_str)
        .map(|s| s.to_string())
        .or_else(|| {
            json.get("thumbnails")
                .and_then(Value::as_array)
                .and_then(|arr| arr.last())
                .and_then(|t| t.get("url"))
                .and_then(Value::as_str)
                .map(|s| s.to_string())
        });

    let duration = json.get("duration").and_then(Value::as_f64);

    let entries_arr = json.get("entries").and_then(Value::as_array);
    let is_playlist = json.get("_type").and_then(Value::as_str) == Some("playlist")
        || entries_arr.is_some()
        || url_hint_playlist;

    let mut playlist_entries = Vec::new();
    let playlist_count = if let Some(arr) = entries_arr {
        for (idx, item) in arr.iter().take(25).enumerate() {
            playlist_entries.push(PlaylistEntryPreview {
                index: idx + 1,
                title: item
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("Item da playlist")
                    .to_string(),
                duration: item.get("duration").and_then(Value::as_f64),
                url: item
                    .get("url")
                    .or_else(|| item.get("webpage_url"))
                    .and_then(Value::as_str)
                    .map(|s| s.to_string()),
            });
        }
        arr.len()
    } else {
        0
    };

    let mut heights = BTreeSet::new();
    let mut parsed_formats: Vec<(u64, FormatStreamInfo)> = Vec::new();

    if let Some(formats) = json.get("formats").and_then(Value::as_array) {
        for f in formats {
            let ext = f.get("ext").and_then(Value::as_str).unwrap_or("").to_string();
            if ext == "mhtml" || ext.is_empty() {
                continue;
            }
            let vcodec = f.get("vcodec").and_then(Value::as_str).unwrap_or("none").to_string();
            let acodec = f.get("acodec").and_then(Value::as_str).unwrap_or("none").to_string();
            if vcodec == "none" && acodec == "none" {
                continue;
            }
            let h_opt = f.get("height").and_then(Value::as_u64);
            if let Some(h) = h_opt {
                if (144..=4320).contains(&h) {
                    heights.insert(h as u32);
                }
            }
            let Some(fid) = f.get("format_id").and_then(Value::as_str) else {
                continue;
            };
            let resolution = match h_opt {
                Some(h) => format!("{h}p"),
                None => "audio".to_string(),
            };
            let fps = f.get("fps").and_then(Value::as_f64).map(|v| v.round() as u32);
            let filesize = f
                .get("filesize")
                .or_else(|| f.get("filesize_approx"))
                .and_then(Value::as_u64);
            let tbr = f.get("tbr").and_then(Value::as_f64).map(|v| v.round() as u32);
            let note = f
                .get("format_note")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();

            let sort_key = h_opt.unwrap_or(0) * 10_000 + u64::from(tbr.unwrap_or(0));
            parsed_formats.push((
                sort_key,
                FormatStreamInfo {
                    format_id: fid.to_string(),
                    ext,
                    resolution,
                    fps,
                    vcodec,
                    acodec,
                    filesize,
                    tbr,
                    note,
                },
            ));
        }
    }

    parsed_formats.sort_by_key(|a| std::cmp::Reverse(a.0));
    let formats: Vec<FormatStreamInfo> = parsed_formats.into_iter().map(|(_, s)| s).take(16).collect();
    let available_heights: Vec<u32> = heights.into_iter().rev().collect();

    let mut chapters = Vec::new();
    if let Some(chs) = json.get("chapters").and_then(Value::as_array) {
        for c in chs.iter().take(40) {
            if let (Some(ct), Some(st), Some(et)) = (
                c.get("title").and_then(Value::as_str),
                c.get("start_time").and_then(Value::as_f64),
                c.get("end_time").and_then(Value::as_f64),
            ) {
                chapters.push(ChapterInfo {
                    title: ct.to_string(),
                    start_time: st,
                    end_time: et,
                });
            }
        }
    }

    let filesize_estimate = json
        .get("filesize_approx")
        .or_else(|| json.get("filesize"))
        .and_then(Value::as_u64);

    MediaPreview {
        url: normalized_url.to_string(),
        title,
        uploader,
        platform,
        platform_label: platform.label().to_string(),
        thumbnail,
        duration,
        is_playlist,
        playlist_count,
        playlist_entries,
        available_heights,
        formats,
        chapters,
        filesize_estimate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_video_probe_with_chapters_heights_and_streams() {
        let sample = json!({
            "title": "Demo 4K",
            "uploader": "TechChannel",
            "duration": 185.0,
            "thumbnail": "https://img.example/t.jpg",
            "formats": [
                { "format_id": "sb0", "ext": "mhtml", "vcodec": "none", "acodec": "none" },
                { "format_id": "140", "ext": "m4a", "vcodec": "none", "acodec": "mp4a.40.2", "tbr": 128.0 },
                { "format_id": "137", "ext": "mp4", "height": 1080, "fps": 60.0, "vcodec": "avc1.640028", "acodec": "none", "tbr": 4200.0 },
                { "format_id": "313", "ext": "webm", "height": 2160, "fps": 30.0, "vcodec": "vp9", "acodec": "none", "tbr": 12000.0 }
            ],
            "chapters": [
                { "title": "Intro", "start_time": 0.0, "end_time": 30.0 }
            ]
        });
        let p = parse_probe_json(&sample, "https://youtu.be/x", Platform::Youtube, false);
        assert_eq!(p.title, "Demo 4K");
        assert_eq!(p.available_heights, vec![2160, 1080]);
        assert_eq!(p.formats.len(), 3);
        assert_eq!(p.formats[0].format_id, "313");
        assert_eq!(p.chapters.len(), 1);
        assert!(!p.is_playlist);
    }
}
