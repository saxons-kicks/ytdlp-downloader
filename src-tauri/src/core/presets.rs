use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetId {
    Whatsapp,
    Editing,
    Music,
    Archive,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerMode {
    Mp4Compatible,
    MkvOriginal,
    AudioOnly,
    VideoOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionCap {
    Best,
    Uhd2160,
    Qhd1440,
    Fhd1080,
    Hd720,
    Sd480,
}

impl ResolutionCap {
    pub fn max_height(&self) -> Option<u32> {
        match self {
            ResolutionCap::Best => None,
            ResolutionCap::Uhd2160 => Some(2160),
            ResolutionCap::Qhd1440 => Some(1440),
            ResolutionCap::Fhd1080 => Some(1080),
            ResolutionCap::Hd720 => Some(720),
            ResolutionCap::Sd480 => Some(480),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioFormat {
    Mp3,
    M4a,
    Opus,
    Flac,
    Wav,
}

impl AudioFormat {
    pub fn as_ytdlp_str(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "mp3",
            AudioFormat::M4a => "m4a",
            AudioFormat::Opus => "opus",
            AudioFormat::Flac => "flac",
            AudioFormat::Wav => "wav",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaylistMode {
    Ask,
    SingleOnly,
    FullPlaylist,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CookiesBrowser {
    None,
    Chrome,
    Edge,
    Firefox,
    Brave,
    Opera,
    Vivaldi,
}

impl CookiesBrowser {
    pub fn as_ytdlp_arg(&self) -> Option<&'static str> {
        match self {
            CookiesBrowser::None => None,
            CookiesBrowser::Chrome => Some("chrome"),
            CookiesBrowser::Edge => Some("edge"),
            CookiesBrowser::Firefox => Some("firefox"),
            CookiesBrowser::Brave => Some("brave"),
            CookiesBrowser::Opera => Some("opera"),
            CookiesBrowser::Vivaldi => Some("vivaldi"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FilenameTemplatePreset {
    #[default]
    UploaderTitle,
    TitleUploader,
    DateUploaderTitle,
    TitleOnly,
    Custom,
}

impl FilenameTemplatePreset {
    pub fn as_ytdlp_template<'a>(&self, custom: &'a str) -> &'a str {
        match self {
            FilenameTemplatePreset::UploaderTitle => "%(uploader,channel,extractor)s - %(title).150B.%(ext)s",
            FilenameTemplatePreset::TitleUploader => "%(title).150B (%(uploader,channel,extractor)s).%(ext)s",
            FilenameTemplatePreset::DateUploaderTitle => {
                "%(upload_date>%Y-%m-%d,release_date>%Y-%m-%d|sem-data)s - %(uploader,channel,extractor)s - %(title).130B.%(ext)s"
            }
            FilenameTemplatePreset::TitleOnly => "%(title).160B.%(ext)s",
            FilenameTemplatePreset::Custom => {
                let t = custom.trim();
                if t.is_empty() {
                    "%(uploader,channel,extractor)s - %(title).150B.%(ext)s"
                } else {
                    t
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FolderOrganization {
    #[default]
    Flat,
    ByPlatform,
    ByChannel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPreset {
    pub id: String,
    pub name: String,
    pub badge: String,
    pub container_mode: ContainerMode,
    pub resolution: ResolutionCap,
    pub audio_format: AudioFormat,
    pub sponsor_block: bool,
    pub subtitles: bool,
    pub embed_metadata: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetDefinition {
    pub id: PresetId,
    pub name: String,
    pub badge: String,
    pub description: String,
    pub container_mode: ContainerMode,
    pub resolution: ResolutionCap,
    pub audio_format: AudioFormat,
    pub normalize_audio: bool,
    pub square_thumbnail: bool,
    pub embed_metadata: bool,
    pub embed_subs: bool,
    pub use_archive: bool,
}

pub fn builtin_presets() -> Vec<PresetDefinition> {
    vec![
        PresetDefinition {
            id: PresetId::Whatsapp,
            name: "WhatsApp / Celular".into(),
            badge: "MP4 H.264".into(),
            description: "MP4 H.264 + AAC ate 720p, abre em qualquer celular, WhatsApp e Telegram sem tela preta.".into(),
            container_mode: ContainerMode::Mp4Compatible,
            resolution: ResolutionCap::Hd720,
            audio_format: AudioFormat::Mp3,
            normalize_audio: false,
            square_thumbnail: false,
            embed_metadata: true,
            embed_subs: false,
            use_archive: false,
        },
        PresetDefinition {
            id: PresetId::Editing,
            name: "Edicao (Premiere / DaVinci)".into(),
            badge: "1080p H.264".into(),
            description: "MP4 H.264 + AAC ate 1080p evitando AV1/Opus que travam em editores de video.".into(),
            container_mode: ContainerMode::Mp4Compatible,
            resolution: ResolutionCap::Fhd1080,
            audio_format: AudioFormat::Wav,
            normalize_audio: false,
            square_thumbnail: false,
            embed_metadata: true,
            embed_subs: false,
            use_archive: false,
        },
        PresetDefinition {
            id: PresetId::Music,
            name: "Musica / Podcast / Carro".into(),
            badge: "MP3 + Capa".into(),
            description: "Audio MP3 alta qualidade com capa quadrada, tags ID3, capitulos e volume normalizado.".into(),
            container_mode: ContainerMode::AudioOnly,
            resolution: ResolutionCap::Best,
            audio_format: AudioFormat::Mp3,
            normalize_audio: true,
            square_thumbnail: true,
            embed_metadata: true,
            embed_subs: false,
            use_archive: false,
        },
        PresetDefinition {
            id: PresetId::Archive,
            name: "Arquivo Definitivo (4K)".into(),
            badge: "4K MKV".into(),
            description: "Maxima qualidade real (4K/AV1/VP9 em MKV) + legendas + capa + anti-duplicata.".into(),
            container_mode: ContainerMode::MkvOriginal,
            resolution: ResolutionCap::Best,
            audio_format: AudioFormat::Flac,
            normalize_audio: false,
            square_thumbnail: false,
            embed_metadata: true,
            embed_subs: true,
            use_archive: true,
        },
        PresetDefinition {
            id: PresetId::Custom,
            name: "Personalizado".into(),
            badge: "Controle Total".into(),
            description: "Escolha livremente formato, resolucao, audio, legendas, recorte e GIF.".into(),
            container_mode: ContainerMode::Mp4Compatible,
            resolution: ResolutionCap::Fhd1080,
            audio_format: AudioFormat::Mp3,
            normalize_audio: false,
            square_thumbnail: false,
            embed_metadata: true,
            embed_subs: false,
            use_archive: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_presets_and_filename_templates_are_complete() {
        let presets = builtin_presets();
        assert_eq!(presets.len(), 5);
        assert!(FilenameTemplatePreset::DateUploaderTitle
            .as_ytdlp_template("")
            .contains("%(upload_date"));
        assert_eq!(
            FilenameTemplatePreset::Custom.as_ytdlp_template("%(title)s.%(ext)s"),
            "%(title)s.%(ext)s"
        );
        assert!(FilenameTemplatePreset::Custom
            .as_ytdlp_template("   ")
            .contains("%(uploader"));
    }
}
