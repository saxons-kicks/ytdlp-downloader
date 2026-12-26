pub mod core;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, State, WindowEvent};
use tokio::sync::Mutex;

use crate::core::args::{build_ytdlp_args, ClipSpec, DownloadRequest};
use crate::core::cleanup::{
    execute_cleanup, scan_cleanup_dir, CleanupCategory, CleanupDeleteResult, CleanupScanResult,
};
use crate::core::config::{archive_file_path, config_file_path, load_config_from, save_config_to, AppConfig};
use crate::core::deps::{
    install_ffmpeg_platform, install_or_update_ytdlp, resolve_ffmpeg, resolve_js_runtime, resolve_ytdlp,
    ActionMessage,
};
use crate::core::doctor::{run_doctor, DoctorReport};
use crate::core::history::{history_file_path, load_history_from, save_history_to, HistoryEntry};
use crate::core::media_tools::{run_media_tool, MediaToolRequest, MediaToolResult};
use crate::core::presets::{builtin_presets, PlaylistMode, PresetDefinition};
use crate::core::probe::{probe_media, MediaPreview};
use crate::core::queue::{DownloadJob, EmitFn, QueueManager};
use crate::core::url::{analyze_url, extract_batch_urls, is_known_media_url, AnalyzedUrl};

pub struct AppState {
    pub config: Arc<Mutex<AppConfig>>,
    pub queue: Arc<QueueManager>,
    pub last_clipboard_url: Arc<Mutex<Option<String>>>,
    pub initial_cli_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupSnapshot {
    version: u8,
    config: AppConfig,
    history: Vec<HistoryEntry>,
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    Ok(state.config.lock().await.clone())
}

#[tauri::command]
async fn save_config(state: State<'_, AppState>, mut config: AppConfig) -> Result<AppConfig, String> {
    config.sanitize();
    save_config_to(&config_file_path(), &config)?;
    state.queue.set_concurrency(config.max_concurrent_downloads).await;
    *state.config.lock().await = config.clone();
    Ok(config)
}

#[tauri::command]
fn get_presets() -> Vec<PresetDefinition> {
    builtin_presets()
}

#[tauri::command]
fn analyze_url_cmd(url: String) -> Result<AnalyzedUrl, String> {
    analyze_url(&url)
}

#[tauri::command]
fn extract_batch_urls_cmd(raw_text: String) -> Vec<AnalyzedUrl> {
    extract_batch_urls(&raw_text)
}

#[tauri::command]
async fn probe_url(state: State<'_, AppState>, url: String) -> Result<MediaPreview, String> {
    let (cookies, proxy) = {
        let cfg = state.config.lock().await;
        (cfg.cookies_browser, cfg.proxy_url.clone())
    };
    probe_media(&url, cookies, &proxy).await
}

#[tauri::command]
fn preview_command(request: DownloadRequest) -> Result<String, String> {
    let ytdlp = resolve_ytdlp()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "yt-dlp".to_string());
    let ffmpeg = resolve_ffmpeg();
    let js_runtime = resolve_js_runtime();
    let archive = archive_file_path();
    let args = build_ytdlp_args(
        &request,
        ffmpeg.as_deref(),
        Some(archive.as_path()),
        js_runtime.as_ref(),
    )?;
    let quoted_args: Vec<String> = args
        .into_iter()
        .map(|a| {
            if a.contains(' ') || a.contains('&') {
                format!("\"{a}\"")
            } else {
                a
            }
        })
        .collect();
    Ok(format!("\"{ytdlp}\" {}", quoted_args.join(" ")))
}

#[tauri::command]
async fn enqueue_download(
    state: State<'_, AppState>,
    request: DownloadRequest,
    title_hint: Option<String>,
    uploader_hint: Option<String>,
    thumbnail_hint: Option<String>,
) -> Result<DownloadJob, String> {
    {
        let mut cfg = state.config.lock().await;
        if !request.output_dir.trim().is_empty() && cfg.output_dir != request.output_dir {
            cfg.output_dir = request.output_dir.clone();
            cfg.push_recent_dir(&request.output_dir);
            let _ = save_config_to(&config_file_path(), &cfg);
        }
    }
    state
        .queue
        .enqueue(request, title_hint, uploader_hint, thumbnail_hint)
        .await
}

#[tauri::command]
async fn enqueue_batch(
    state: State<'_, AppState>,
    urls: Vec<String>,
    base_request: DownloadRequest,
) -> Result<Vec<DownloadJob>, String> {
    if urls.is_empty() {
        return Err("Nenhum link valido encontrado para enfileirar.".into());
    }
    let mut created = Vec::new();
    for u in urls.into_iter().take(100) {
        let mut req = base_request.clone();
        req.url = u;
        if let Ok(job) = state.queue.enqueue(req, None, None, None).await {
            created.push(job);
        }
    }
    if created.is_empty() {
        return Err("Nenhum link valido pode ser adicionado a fila.".into());
    }
    Ok(created)
}

#[tauri::command]
async fn list_queue(state: State<'_, AppState>) -> Result<Vec<DownloadJob>, String> {
    Ok(state.queue.list_jobs().await)
}

#[tauri::command]
async fn cancel_job(state: State<'_, AppState>, job_id: String) -> Result<(), String> {
    state.queue.cancel_job(&job_id).await;
    Ok(())
}

#[tauri::command]
async fn pause_job(state: State<'_, AppState>, job_id: String) -> Result<(), String> {
    state.queue.pause_job(&job_id).await;
    Ok(())
}

#[tauri::command]
async fn resume_job(state: State<'_, AppState>, job_id: String) -> Result<DownloadJob, String> {
    state.queue.resume_job(&job_id).await
}

#[tauri::command]
async fn pause_all_jobs(state: State<'_, AppState>) -> Result<Vec<DownloadJob>, String> {
    Ok(state.queue.pause_all().await)
}

#[tauri::command]
async fn resume_all_paused_jobs(state: State<'_, AppState>) -> Result<usize, String> {
    Ok(state.queue.resume_all_paused().await)
}

#[tauri::command]
async fn retry_all_failed_jobs(state: State<'_, AppState>) -> Result<usize, String> {
    Ok(state.queue.retry_all_failed().await)
}

#[tauri::command]
async fn retry_job(state: State<'_, AppState>, job_id: String) -> Result<DownloadJob, String> {
    state.queue.retry_job(&job_id).await
}

#[tauri::command]
async fn remove_job(state: State<'_, AppState>, job_id: String) -> Result<Vec<DownloadJob>, String> {
    Ok(state.queue.remove_job(&job_id).await)
}

#[tauri::command]
async fn clear_finished_jobs(state: State<'_, AppState>) -> Result<Vec<DownloadJob>, String> {
    Ok(state.queue.clear_finished().await)
}

#[tauri::command]
fn get_history() -> Vec<HistoryEntry> {
    load_history_from(&history_file_path())
}

#[tauri::command]
fn delete_history_item(id: String) -> Result<Vec<HistoryEntry>, String> {
    let path = history_file_path();
    let mut list = load_history_from(&path);
    list.retain(|e| e.id != id);
    save_history_to(&path, &list)?;
    Ok(list)
}

#[tauri::command]
fn clear_history() -> Result<(), String> {
    save_history_to(&history_file_path(), &[])
}

#[tauri::command]
fn scan_cleanup(directory: String, category: CleanupCategory) -> Result<CleanupScanResult, String> {
    scan_cleanup_dir(&PathBuf::from(directory), category)
}

#[tauri::command]
fn execute_cleanup_cmd(
    directory: String,
    paths: Vec<String>,
    use_trash: bool,
) -> Result<CleanupDeleteResult, String> {
    execute_cleanup(&PathBuf::from(directory), &paths, use_trash)
}

#[tauri::command]
async fn run_doctor_cmd(state: State<'_, AppState>) -> Result<DoctorReport, String> {
    let out_dir = state.config.lock().await.output_dir.clone();
    tokio::task::spawn_blocking(move || run_doctor(&out_dir))
        .await
        .map_err(|e| format!("Falha ao executar diagnostico: {e}"))
}

#[tauri::command]
async fn install_ytdlp_cmd() -> Result<ActionMessage, String> {
    install_or_update_ytdlp().await
}

#[tauri::command]
async fn install_ffmpeg_cmd() -> Result<ActionMessage, String> {
    install_ffmpeg_platform().await
}

#[tauri::command]
async fn run_media_tool_cmd(request: MediaToolRequest) -> Result<MediaToolResult, String> {
    run_media_tool(request).await
}

#[tauri::command]
async fn pick_folder(initial_dir: Option<String>) -> Result<Option<String>, String> {
    let mut dialog = rfd::AsyncFileDialog::new().set_title("Selecione a pasta de destino");
    if let Some(dir) = initial_dir {
        let p = PathBuf::from(&dir);
        if p.is_dir() {
            dialog = dialog.set_directory(p);
        }
    }
    let picked = dialog.pick_folder().await;
    Ok(picked.map(|h| h.path().to_string_lossy().to_string()))
}

#[tauri::command]
async fn pick_media_file(initial_dir: Option<String>) -> Result<Option<String>, String> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title("Selecione um arquivo de video ou audio local")
        .add_filter(
            "Midia",
            &["mp4", "mkv", "webm", "mov", "avi", "flv", "mp3", "m4a", "wav", "flac", "opus"],
        );
    if let Some(dir) = initial_dir {
        let p = PathBuf::from(&dir);
        if p.is_dir() {
            dialog = dialog.set_directory(p);
        }
    }
    let picked = dialog.pick_file().await;
    Ok(picked.map(|h| h.path().to_string_lossy().to_string()))
}

#[tauri::command]
async fn pick_batch_txt_file() -> Result<Option<Vec<AnalyzedUrl>>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Importar lista de links (.txt)")
        .add_filter("Arquivos de texto", &["txt", "list", "urls"])
        .pick_file()
        .await;

    let Some(handle) = picked else {
        return Ok(None);
    };
    let content = tokio::fs::read_to_string(handle.path())
        .await
        .map_err(|e| format!("Falha ao ler arquivo de links: {e}"))?;
    Ok(Some(extract_batch_urls(&content)))
}

#[tauri::command]
async fn export_backup_json(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Exportar backup PulseDL (.json)")
        .set_file_name("pulsedl-backup.json")
        .add_filter("JSON", &["json"])
        .save_file()
        .await;
    let Some(handle) = picked else {
        return Ok(None);
    };
    let snapshot = BackupSnapshot {
        version: 1,
        config: state.config.lock().await.clone(),
        history: load_history_from(&history_file_path()),
    };
    let content = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| format!("Falha ao serializar backup: {e}"))?;
    tokio::fs::write(handle.path(), content)
        .await
        .map_err(|e| format!("Falha ao gravar backup: {e}"))?;
    Ok(Some(handle.path().to_string_lossy().to_string()))
}

#[tauri::command]
async fn import_backup_json(state: State<'_, AppState>) -> Result<Option<AppConfig>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Importar backup PulseDL (.json)")
        .add_filter("JSON", &["json"])
        .pick_file()
        .await;
    let Some(handle) = picked else {
        return Ok(None);
    };
    let raw = tokio::fs::read_to_string(handle.path())
        .await
        .map_err(|e| format!("Falha ao ler arquivo de backup: {e}"))?;
    let mut snapshot: BackupSnapshot = serde_json::from_str(&raw)
        .map_err(|e| format!("Arquivo de backup invalido ou corrompido: {e}"))?;

    snapshot.config.sanitize();
    save_config_to(&config_file_path(), &snapshot.config)?;
    save_history_to(&history_file_path(), &snapshot.history)?;
    state
        .queue
        .set_concurrency(snapshot.config.max_concurrent_downloads)
        .await;
    *state.config.lock().await = snapshot.config.clone();
    Ok(Some(snapshot.config))
}

#[tauri::command]
fn read_clipboard_media_url() -> Option<AnalyzedUrl> {
    let mut cb = arboard::Clipboard::new().ok()?;
    let text = cb.get_text().ok()?;
    is_known_media_url(&text)
}

#[tauri::command]
fn copy_to_clipboard(text: String) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| format!("Falha ao acessar clipboard: {e}"))?;
    cb.set_text(text)
        .map_err(|e| format!("Falha ao copiar para clipboard: {e}"))
}

#[tauri::command]
fn clear_download_archive() -> Result<String, String> {
    let path = archive_file_path();
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Falha ao limpar archive: {e}"))?;
        Ok("Lista Anti-Duplicata (download-archive.txt) limpa com sucesso.".into())
    } else {
        Ok("Lista Anti-Duplicata ja estava vazia.".into())
    }
}

#[tauri::command]
fn open_path_in_os(path: String) -> Result<(), String> {
    let target = PathBuf::from(path.trim());
    if !target.exists() {
        return Err("Arquivo ou pasta nao encontrado no disco.".into());
    }
    open::that(&target).map_err(|e| format!("Nao foi possivel abrir o caminho: {e}"))
}

#[tauri::command]
fn reveal_in_folder(path: String) -> Result<(), String> {
    let target = PathBuf::from(path.trim());
    if !target.exists() {
        return Err("Arquivo nao encontrado no disco.".into());
    }
    let folder = if target.is_dir() {
        target
    } else {
        target
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or(target)
    };
    open::that(&folder).map_err(|e| format!("Nao foi possivel abrir a pasta: {e}"))
}

#[tauri::command]
fn get_initial_cli_url(state: State<'_, AppState>) -> Option<String> {
    state.initial_cli_url.clone()
}

fn find_cli_url() -> Option<String> {
    std::env::args()
        .skip(1)
        .find_map(|arg| analyze_url(&arg).ok().map(|a| a.normalized))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_config = load_config_from(&config_file_path());
    let initial_cli_url = find_cli_url();

    tauri::Builder::default()
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.app_handle().state::<AppState>();
                let close_to_tray = state
                    .config
                    .try_lock()
                    .map(|c| c.close_to_tray)
                    .unwrap_or(false);
                if close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(move |app| {
            let app_handle = app.handle().clone();
            let emitter: EmitFn = Arc::new(move |event_name: &str, payload: serde_json::Value| {
                let _ = app_handle.emit(event_name, payload);
            });

            let config_arc = Arc::new(Mutex::new(initial_config.clone()));
            let queue_arc = Arc::new(QueueManager::new(
                initial_config.max_concurrent_downloads,
                Arc::clone(&emitter),
            ));
            let last_clip_arc = Arc::new(Mutex::new(None::<String>));

            // System tray setup
            let show_item = MenuItem::with_id(app, "show", "Abrir PulseDL", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            if let Some(icon) = app.default_window_icon().cloned() {
                let _ = TrayIconBuilder::new()
                    .icon(icon)
                    .tooltip("PulseDL — Transparent yt-dlp Studio")
                    .menu(&tray_menu)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show" => {
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            if let Some(win) = tray.app_handle().get_webview_window("main") {
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                    })
                    .build(app);
            }

            // Background Clipboard Radar (opt-in via settings)
            let radar_cfg = Arc::clone(&config_arc);
            let radar_queue = Arc::clone(&queue_arc);
            let radar_last = Arc::clone(&last_clip_arc);
            let radar_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut ticker = tokio::time::interval(Duration::from_millis(1600));
                loop {
                    ticker.tick().await;
                    let cfg = radar_cfg.lock().await.clone();
                    if !cfg.clipboard_radar {
                        continue;
                    }
                    let detected = tokio::task::spawn_blocking(|| {
                        let mut cb = arboard::Clipboard::new().ok()?;
                        let txt = cb.get_text().ok()?;
                        is_known_media_url(&txt)
                    })
                    .await
                    .ok()
                    .flatten();

                    if let Some(analyzed) = detected {
                        let mut last = radar_last.lock().await;
                        if last.as_deref() == Some(analyzed.normalized.as_str()) {
                            continue;
                        }
                        *last = Some(analyzed.normalized.clone());
                        drop(last);

                        let _ = radar_handle.emit("clipboard-url-detected", &analyzed);

                        if cfg.radar_auto_queue {
                            let req = DownloadRequest {
                                url: analyzed.normalized.clone(),
                                output_dir: cfg.output_dir.clone(),
                                preset: cfg.default_preset,
                                container_mode: cfg.container_mode,
                                resolution: cfg.resolution,
                                audio_format: cfg.audio_format,
                                playlist_mode: if cfg.playlist_mode == PlaylistMode::FullPlaylist {
                                    PlaylistMode::FullPlaylist
                                } else {
                                    PlaylistMode::SingleOnly
                                },
                                playlist_items: None,
                                playlist_subfolder: cfg.playlist_subfolder,
                                sponsor_block: cfg.sponsor_block,
                                sponsor_block_categories: cfg.sponsor_block_categories.clone(),
                                subtitles: cfg.subtitles,
                                auto_subtitles: cfg.auto_subtitles,
                                keep_external_srt: cfg.keep_external_srt,
                                subtitle_langs: cfg.subtitle_langs.clone(),
                                embed_metadata: cfg.embed_metadata,
                                use_download_archive: cfg.use_download_archive,
                                cookies_browser: cfg.cookies_browser,
                                restrict_filenames: cfg.restrict_filenames,
                                filename_template: cfg.filename_template,
                                custom_filename_template: cfg.custom_filename_template.clone(),
                                folder_organization: cfg.folder_organization,
                                rate_limit: cfg.rate_limit.clone(),
                                proxy_url: cfg.proxy_url.clone(),
                                format_id_override: None,
                                thumbnail_only: false,
                                clip: ClipSpec::default(),
                            };
                            let _ = radar_queue.enqueue(req, None, None, None).await;
                        }
                    }
                }
            });

            app.manage(AppState {
                config: config_arc,
                queue: queue_arc,
                last_clipboard_url: last_clip_arc,
                initial_cli_url,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            get_presets,
            analyze_url_cmd,
            extract_batch_urls_cmd,
            probe_url,
            preview_command,
            enqueue_download,
            enqueue_batch,
            list_queue,
            cancel_job,
            pause_job,
            resume_job,
            pause_all_jobs,
            resume_all_paused_jobs,
            retry_all_failed_jobs,
            retry_job,
            remove_job,
            clear_finished_jobs,
            get_history,
            delete_history_item,
            clear_history,
            scan_cleanup,
            execute_cleanup_cmd,
            run_doctor_cmd,
            install_ytdlp_cmd,
            install_ffmpeg_cmd,
            run_media_tool_cmd,
            pick_folder,
            pick_media_file,
            pick_batch_txt_file,
            export_backup_json,
            import_backup_json,
            read_clipboard_media_url,
            copy_to_clipboard,
            clear_download_archive,
            open_path_in_os,
            reveal_in_folder,
            get_initial_cli_url,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar PulseDL");
}
