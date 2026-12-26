use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::args::{build_gif_ffmpeg_args, is_valid_timestamp};
use super::deps::{configure_tokio_command, resolve_ffmpeg};
use super::presets::AudioFormat;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaToolOp {
    ExtractAudio,
    CompressWhatsapp,
    TrimClip,
    ConvertGif,
    RemuxMp4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaToolRequest {
    pub input_path: String,
    pub output_dir: Option<String>,
    pub operation: MediaToolOp,
    pub audio_format: AudioFormat,
    pub start_time: String,
    pub end_time: String,
    pub gif_fps: u8,
    pub gif_width: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaToolResult {
    pub ok: bool,
    pub output_path: String,
    pub output_size_bytes: u64,
    pub message: String,
}

pub fn derive_tool_output_path(input: &Path, output_dir: Option<&Path>, op: MediaToolOp, audio_fmt: AudioFormat) -> PathBuf {
    let dir = output_dir
        .filter(|d| !d.as_os_str().is_empty())
        .or_else(|| input.parent())
        .unwrap_or_else(|| Path::new("."));
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "midia".into());

    match op {
        MediaToolOp::ExtractAudio => dir.join(format!("{stem}_audio.{}", audio_fmt.as_ytdlp_str())),
        MediaToolOp::CompressWhatsapp => dir.join(format!("{stem}_whatsapp.mp4")),
        MediaToolOp::TrimClip => {
            let ext = input
                .extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_else(|| "mp4".into());
            dir.join(format!("{stem}_clip.{ext}"))
        }
        MediaToolOp::ConvertGif => dir.join(format!("{stem}.gif")),
        MediaToolOp::RemuxMp4 => dir.join(format!("{stem}_remux.mp4")),
    }
}

pub fn build_media_tool_args(req: &MediaToolRequest, output: &Path) -> Result<Vec<String>, String> {
    let input = Path::new(req.input_path.trim());
    if req.input_path.trim().is_empty() {
        return Err("Selecione um arquivo de midia local primeiro.".into());
    }

    let start = req.start_time.trim();
    let end = req.end_time.trim();
    if !start.is_empty() && !is_valid_timestamp(start) {
        return Err("Tempo inicial invalido. Use MM:SS ou HH:MM:SS.".into());
    }
    if !end.is_empty() && !is_valid_timestamp(end) {
        return Err("Tempo final invalido. Use MM:SS ou HH:MM:SS.".into());
    }

    match req.operation {
        MediaToolOp::ExtractAudio => {
            let mut args = vec!["-y".into(), "-i".into(), input.to_string_lossy().to_string(), "-vn".into()];
            match req.audio_format {
                AudioFormat::Mp3 => args.extend(["-c:a".into(), "libmp3lame".into(), "-q:a".into(), "0".into()]),
                AudioFormat::M4a => args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "192k".into()]),
                AudioFormat::Opus => args.extend(["-c:a".into(), "libopus".into(), "-b:a".into(), "160k".into()]),
                AudioFormat::Flac => args.extend(["-c:a".into(), "flac".into()]),
                AudioFormat::Wav => args.extend(["-c:a".into(), "pcm_s16le".into()]),
            }
            args.push(output.to_string_lossy().to_string());
            Ok(args)
        }
        MediaToolOp::CompressWhatsapp => Ok(vec![
            "-y".into(),
            "-i".into(),
            input.to_string_lossy().to_string(),
            "-vf".into(),
            "scale='min(1280,iw)':-2".into(),
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "medium".into(),
            "-crf".into(),
            "26".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "128k".into(),
            "-movflags".into(),
            "+faststart".into(),
            output.to_string_lossy().to_string(),
        ]),
        MediaToolOp::TrimClip => {
            if start.is_empty() && end.is_empty() {
                return Err("Informe ao menos o tempo inicial ou final para recortar.".into());
            }
            let mut args = vec!["-y".into()];
            if !start.is_empty() {
                args.extend(["-ss".into(), start.to_string()]);
            }
            args.extend(["-i".into(), input.to_string_lossy().to_string()]);
            if !end.is_empty() {
                args.extend(["-to".into(), end.to_string()]);
            }
            args.extend([
                "-c:v".into(),
                "libx264".into(),
                "-crf".into(),
                "20".into(),
                "-c:a".into(),
                "aac".into(),
                "-movflags".into(),
                "+faststart".into(),
                output.to_string_lossy().to_string(),
            ]);
            Ok(args)
        }
        MediaToolOp::ConvertGif => {
            let mut args = build_gif_ffmpeg_args(input, output, req.gif_fps, req.gif_width);
            // Insert optional -ss / -to before -i
            if !start.is_empty() || !end.is_empty() {
                let mut prefix = vec!["-y".into()];
                if !start.is_empty() {
                    prefix.extend(["-ss".into(), start.to_string()]);
                }
                if !end.is_empty() {
                    prefix.extend(["-to".into(), end.to_string()]);
                }
                prefix.extend(args.into_iter().skip(1));
                args = prefix;
            }
            Ok(args)
        }
        MediaToolOp::RemuxMp4 => Ok(vec![
            "-y".into(),
            "-i".into(),
            input.to_string_lossy().to_string(),
            "-c".into(),
            "copy".into(),
            "-movflags".into(),
            "+faststart".into(),
            output.to_string_lossy().to_string(),
        ]),
    }
}

pub async fn run_media_tool(req: MediaToolRequest) -> Result<MediaToolResult, String> {
    let input = PathBuf::from(req.input_path.trim());
    if !input.is_file() {
        return Err("Arquivo de entrada nao encontrado no disco.".into());
    }
    let ffmpeg = resolve_ffmpeg()
        .ok_or_else(|| "FFmpeg nao encontrado. Instale na aba 'Doctor & Deps'.".to_string())?;

    let out_dir = req.output_dir.as_deref().map(Path::new);
    if let Some(d) = out_dir {
        if !d.as_os_str().is_empty() {
            std::fs::create_dir_all(d)
                .map_err(|e| format!("Nao foi possivel criar pasta de saida: {e}"))?;
        }
    }
    let output_path = derive_tool_output_path(&input, out_dir, req.operation, req.audio_format);
    let args = build_media_tool_args(&req, &output_path)?;

    let mut cmd = tokio::process::Command::new(&ffmpeg);
    configure_tokio_command(&mut cmd);
    let out = cmd
        .args(&args)
        .output()
        .await
        .map_err(|e| format!("Falha ao executar FFmpeg: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let tail = err
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("FFmpeg retornou erro durante o processamento.");
        return Err(format!("Falha no Estudio FFmpeg: {tail}"));
    }

    let size = std::fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
    Ok(MediaToolResult {
        ok: true,
        output_path: output_path.to_string_lossy().to_string(),
        output_size_bytes: size,
        message: format!("Arquivo gerado com sucesso: {}", output_path.display()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_args_for_all_local_ffmpeg_operations() {
        let base = MediaToolRequest {
            input_path: "C:\\Videos\\demo.mkv".into(),
            output_dir: Some("C:\\Out".into()),
            operation: MediaToolOp::RemuxMp4,
            audio_format: AudioFormat::Mp3,
            start_time: String::new(),
            end_time: String::new(),
            gif_fps: 15,
            gif_width: 480,
        };
        let out = derive_tool_output_path(Path::new(&base.input_path), Some(Path::new("C:\\Out")), MediaToolOp::RemuxMp4, AudioFormat::Mp3);
        assert!(out.to_string_lossy().ends_with("demo_remux.mp4"));
        let remux = build_media_tool_args(&base, &out).unwrap();
        assert!(remux.contains(&"copy".to_string()));

        let mut wa = base.clone();
        wa.operation = MediaToolOp::CompressWhatsapp;
        let wa_args = build_media_tool_args(&wa, Path::new("out.mp4")).unwrap();
        assert!(wa_args.contains(&"libx264".to_string()));
        assert!(wa_args.contains(&"yuv420p".to_string()));

        let mut trim = base.clone();
        trim.operation = MediaToolOp::TrimClip;
        assert!(build_media_tool_args(&trim, Path::new("clip.mkv")).is_err());
        trim.start_time = "00:10".into();
        trim.end_time = "00:25".into();
        let trim_args = build_media_tool_args(&trim, Path::new("clip.mkv")).unwrap();
        assert!(trim_args.contains(&"-ss".to_string()));
        assert!(trim_args.contains(&"-to".to_string()));

        let mut gif = base.clone();
        gif.operation = MediaToolOp::ConvertGif;
        gif.start_time = "00:02".into();
        let gif_args = build_media_tool_args(&gif, Path::new("clip.gif")).unwrap();
        assert!(gif_args.contains(&"-ss".to_string()));
        assert!(gif_args.iter().any(|a| a.contains("palettegen")));
    }

    #[tokio::test]
    async fn executes_all_five_studio_operations_with_local_ffmpeg() {
        let Some(ffmpeg) = resolve_ffmpeg() else {
            return; // Skip gracefully only if FFmpeg is absent in CI
        };
        let dir = tempfile::tempdir().unwrap();
        let sample_mkv = dir.path().join("sample.mkv");

        // Create a real 1.5s synthetic video + 440Hz tone MKV using local FFmpeg
        let mut gen = tokio::process::Command::new(&ffmpeg);
        configure_tokio_command(&mut gen);
        let status = gen
            .args([
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=1.5:size=320x240:rate=15",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1.5",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                sample_mkv.to_str().unwrap(),
            ])
            .status()
            .await
            .unwrap();
        assert!(status.success(), "failed to generate synthetic test MKV");

        let out_dir = dir.path().join("out");
        let base = MediaToolRequest {
            input_path: sample_mkv.to_string_lossy().to_string(),
            output_dir: Some(out_dir.to_string_lossy().to_string()),
            operation: MediaToolOp::RemuxMp4,
            audio_format: AudioFormat::Mp3,
            start_time: String::new(),
            end_time: String::new(),
            gif_fps: 10,
            gif_width: 240,
        };

        // 1. Remux MKV -> MP4
        let r1 = run_media_tool(base.clone()).await.unwrap();
        assert!(r1.ok && r1.output_size_bytes > 1000 && r1.output_path.ends_with(".mp4"));

        // 2. Extract Audio -> MP3
        let r2 = run_media_tool(MediaToolRequest {
            operation: MediaToolOp::ExtractAudio,
            ..base.clone()
        })
        .await
        .unwrap();
        assert!(r2.ok && r2.output_size_bytes > 1000 && r2.output_path.ends_with(".mp3"));

        // 3. Compress WhatsApp MP4
        let r3 = run_media_tool(MediaToolRequest {
            operation: MediaToolOp::CompressWhatsapp,
            ..base.clone()
        })
        .await
        .unwrap();
        assert!(r3.ok && r3.output_size_bytes > 1000 && r3.output_path.ends_with("_whatsapp.mp4"));

        // 4. Trim Clip (00:00 -> 00:01)
        let r4 = run_media_tool(MediaToolRequest {
            operation: MediaToolOp::TrimClip,
            start_time: "00:00".into(),
            end_time: "00:01".into(),
            ..base.clone()
        })
        .await
        .unwrap();
        assert!(r4.ok && r4.output_size_bytes > 1000);

        // 5. Convert to palette-optimized GIF
        let r5 = run_media_tool(MediaToolRequest {
            operation: MediaToolOp::ConvertGif,
            start_time: "00:00".into(),
            end_time: "00:01".into(),
            ..base
        })
        .await
        .unwrap();
        assert!(r5.ok && r5.output_size_bytes > 1000 && r5.output_path.ends_with(".gif"));
    }
}
