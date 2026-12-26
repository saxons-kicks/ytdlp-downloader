use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Youtube,
    Instagram,
    Tiktok,
    TwitterX,
    Twitch,
    Soundcloud,
    Vimeo,
    Reddit,
    Generic,
}

impl Platform {
    pub fn label(&self) -> &'static str {
        match self {
            Platform::Youtube => "YouTube",
            Platform::Instagram => "Instagram",
            Platform::Tiktok => "TikTok",
            Platform::TwitterX => "X / Twitter",
            Platform::Twitch => "Twitch",
            Platform::Soundcloud => "SoundCloud",
            Platform::Vimeo => "Vimeo",
            Platform::Reddit => "Reddit",
            Platform::Generic => "Web",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzedUrl {
    pub normalized: String,
    pub platform: Platform,
    pub platform_label: String,
    pub is_playlist: bool,
    pub host: String,
}

pub fn detect_platform(host: &str) -> Platform {
    let h = host.to_ascii_lowercase();
    if h == "youtu.be" || h.ends_with(".youtube.com") || h == "youtube.com" || h == "music.youtube.com" {
        Platform::Youtube
    } else if h == "instagram.com" || h.ends_with(".instagram.com") || h == "instagr.am" {
        Platform::Instagram
    } else if h == "tiktok.com" || h.ends_with(".tiktok.com") {
        Platform::Tiktok
    } else if h == "x.com" || h.ends_with(".x.com") || h == "twitter.com" || h.ends_with(".twitter.com") {
        Platform::TwitterX
    } else if h == "twitch.tv" || h.ends_with(".twitch.tv") {
        Platform::Twitch
    } else if h == "soundcloud.com" || h.ends_with(".soundcloud.com") {
        Platform::Soundcloud
    } else if h == "vimeo.com" || h.ends_with(".vimeo.com") {
        Platform::Vimeo
    } else if h == "reddit.com" || h.ends_with(".reddit.com") || h == "redd.it" || h == "v.redd.it" {
        Platform::Reddit
    } else {
        Platform::Generic
    }
}

pub fn is_playlist_url(parsed: &Url, platform: Platform) -> bool {
    let path = parsed.path().to_ascii_lowercase();
    let has_list_param = parsed
        .query_pairs()
        .any(|(k, v)| k.eq_ignore_ascii_case("list") && !v.trim().is_empty());

    match platform {
        Platform::Youtube => has_list_param || path.starts_with("/playlist"),
        Platform::Soundcloud => path.contains("/sets/"),
        Platform::Twitch => path.contains("/collections/"),
        _ => has_list_param || path.contains("/playlist"),
    }
}

pub fn analyze_url(raw: &str) -> Result<AnalyzedUrl, String> {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    if trimmed.is_empty() {
        return Err("Link vazio.".into());
    }
    if trimmed.len() > 4096 {
        return Err("Link excessivamente longo.".into());
    }
    let parsed = Url::parse(trimmed).map_err(|_| "URL invalida. Use um link completo (https://...).".to_string())?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err("Apenas links HTTP/HTTPS sao suportados.".into()),
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "URL sem dominio valido.".to_string())?
        .to_string();

    let platform = detect_platform(&host);
    let is_playlist = is_playlist_url(&parsed, platform);

    Ok(AnalyzedUrl {
        normalized: parsed.to_string(),
        platform,
        platform_label: platform.label().to_string(),
        is_playlist,
        host,
    })
}

/// Checks if clipboard text looks like a known media URL worth alerting in Radar mode.
pub fn is_known_media_url(raw: &str) -> Option<AnalyzedUrl> {
    let trimmed = raw.trim();
    if trimmed.contains('\n') || trimmed.contains(' ') {
        return None;
    }
    let analyzed = analyze_url(trimmed).ok()?;
    if analyzed.platform != Platform::Generic {
        Some(analyzed)
    } else {
        None
    }
}

/// Extracts all valid HTTP(S) URLs from multi-line pasted text or a `.txt` batch file.
/// Ignores blank lines and `#` comment lines, and deduplicates preserving order.
pub fn extract_batch_urls(input: &str) -> Vec<AnalyzedUrl> {
    let mut results = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        for token in trimmed.split_whitespace() {
            if let Ok(analyzed) = analyze_url(token) {
                if seen.insert(analyzed.normalized.clone()) {
                    results.push(analyzed);
                }
            }
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_youtube_playlist_with_ampersand() {
        let res = analyze_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ&list=PL12345&index=2").unwrap();
        assert_eq!(res.platform, Platform::Youtube);
        assert!(res.is_playlist);
    }

    #[test]
    fn detects_single_youtube_video() {
        let res = analyze_url("https://youtu.be/dQw4w9WgXcQ").unwrap();
        assert_eq!(res.platform, Platform::Youtube);
        assert!(!res.is_playlist);
    }

    #[test]
    fn detects_multi_platform_hosts() {
        assert_eq!(analyze_url("https://www.instagram.com/reel/abc/").unwrap().platform, Platform::Instagram);
        assert_eq!(analyze_url("https://www.tiktok.com/@user/video/123").unwrap().platform, Platform::Tiktok);
        assert_eq!(analyze_url("https://x.com/user/status/999").unwrap().platform, Platform::TwitterX);
        assert_eq!(analyze_url("https://clips.twitch.tv/FunClip").unwrap().platform, Platform::Twitch);
        assert!(analyze_url("https://soundcloud.com/artist/sets/mix").unwrap().is_playlist);
    }

    #[test]
    fn rejects_non_http_schemes() {
        assert!(analyze_url("file:///C:/Windows/win.ini").is_err());
        assert!(analyze_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn extracts_deduplicated_batch_urls() {
        let text = "# Lista de videos\nhttps://youtu.be/aaa\n\nhttps://youtu.be/bbb\nhttps://youtu.be/aaa\ninvalid-line\n";
        let urls = extract_batch_urls(text);
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0].normalized, "https://youtu.be/aaa");
        assert_eq!(urls[1].normalized, "https://youtu.be/bbb");
    }
}
