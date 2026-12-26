use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::{Mutex, Semaphore};
use uuid::Uuid;

use super::args::{
    build_gif_ffmpeg_args, build_ytdlp_args, parse_final_file_line, parse_progress_line, DownloadRequest,
};
use super::config::archive_file_path;
use super::deps::{configure_tokio_command, resolve_ffmpeg, resolve_js_runtime, resolve_ytdlp};
use super::errors::{diagnose_ytdlp_error, FriendlyError};
use super::history::{append_history_to, history_file_path, HistoryEntry};
use super::presets::{ContainerMode, PresetId};
use super::queue_store::{load_queue_from, queue_file_path, save_queue_to};
use super::url::{analyze_url, Platform};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Downloading,
    PostProcessing,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadJob {
    pub id: String,
    pub url: String,
    pub title: String,
    pub uploader: String,
    pub thumbnail: Option<String>,
    pub platform: Platform,
    pub platform_label: String,
    pub preset: PresetId,
    pub output_dir: String,
    pub status: JobStatus,
    pub phase_label: String,
    pub percent: f32,
    pub speed: String,
    pub eta: String,
    pub downloaded: String,
    pub total: String,
    pub final_file: Option<String>,
    pub error: Option<FriendlyError>,
    pub created_at: DateTime<Utc>,
    pub request: DownloadRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    pub job_id: Option<String>,
    pub timestamp: String,
    pub level: String,
    pub text: String,
}

pub type EmitFn = Arc<dyn Fn(&str, serde_json::Value) + Send + Sync>;

pub struct QueueManager {
    jobs: Arc<Mutex<Vec<DownloadJob>>>,
    cancel_flags: Arc<Mutex<HashMap<String, tokio::sync::oneshot::Sender<()>>>>,
    semaphore: Arc<Mutex<(u8, Arc<Semaphore>)>>,
    emitter: EmitFn,
}

impl QueueManager {
    pub fn new(max_concurrent: u8, emitter: EmitFn) -> Self {
        let clamped = max_concurrent.clamp(1, 5);
        let initial_jobs = load_queue_from(&queue_file_path());
        Self {
            jobs: Arc::new(Mutex::new(initial_jobs)),
            cancel_flags: Arc::new(Mutex::new(HashMap::new())),
            semaphore: Arc::new(Mutex::new((clamped, Arc::new(Semaphore::new(clamped as usize))))),
            emitter,
        }
    }

    pub async fn set_concurrency(&self, max_concurrent: u8) {
        let clamped = max_concurrent.clamp(1, 5);
        let mut guard = self.semaphore.lock().await;
        if guard.0 != clamped {
            *guard = (clamped, Arc::new(Semaphore::new(clamped as usize)));
        }
    }

    pub async fn list_jobs(&self) -> Vec<DownloadJob> {
        self.jobs.lock().await.clone()
    }

    pub async fn clear_finished(&self) -> Vec<DownloadJob> {
        let mut guard = self.jobs.lock().await;
        guard.retain(|j| {
            matches!(
                j.status,
                JobStatus::Queued | JobStatus::Downloading | JobStatus::PostProcessing | JobStatus::Paused
            )
        });
        let snapshot = guard.clone();
        drop(guard);
        self.persist_and_emit(&snapshot);
        snapshot
    }

    pub async fn remove_job(&self, job_id: &str) -> Vec<DownloadJob> {
        self.cancel_job(job_id).await;
        let mut guard = self.jobs.lock().await;
        guard.retain(|j| j.id != job_id);
        let snapshot = guard.clone();
        drop(guard);
        self.persist_and_emit(&snapshot);
        snapshot
    }

    pub async fn cancel_job(&self, job_id: &str) {
        self.stop_job_with_status(job_id, JobStatus::Cancelled, "Cancelado pelo usuario")
            .await;
    }

    pub async fn pause_job(&self, job_id: &str) {
        self.stop_job_with_status(job_id, JobStatus::Paused, "Pausado (pronto para retomar)")
            .await;
    }

    pub async fn pause_all(&self) -> Vec<DownloadJob> {
        let active_ids: Vec<String> = {
            let guard = self.jobs.lock().await;
            guard
                .iter()
                .filter(|j| matches!(j.status, JobStatus::Queued | JobStatus::Downloading | JobStatus::PostProcessing))
                .map(|j| j.id.clone())
                .collect()
        };
        for id in active_ids {
            self.pause_job(&id).await;
        }
        self.list_jobs().await
    }

    pub async fn resume_job(&self, job_id: &str) -> Result<DownloadJob, String> {
        let job_opt = {
            let guard = self.jobs.lock().await;
            guard.iter().find(|j| j.id == job_id).cloned()
        };
        let old = job_opt.ok_or_else(|| "Item nao encontrado na fila.".to_string())?;
        if matches!(old.status, JobStatus::Queued | JobStatus::Downloading | JobStatus::PostProcessing) {
            return Ok(old);
        }

        let ytdlp = resolve_ytdlp()
            .ok_or_else(|| "yt-dlp nao encontrado. Instale na aba 'Doctor & Deps'.".to_string())?;
        let ffmpeg = resolve_ffmpeg();
        let js_runtime = resolve_js_runtime();
        let archive = archive_file_path();
        let ytdlp_args = build_ytdlp_args(
            &old.request,
            ffmpeg.as_deref(),
            Some(archive.as_path()),
            js_runtime.as_ref(),
        )?;

        let updated = {
            let mut guard = self.jobs.lock().await;
            let Some(j) = guard.iter_mut().find(|j| j.id == job_id) else {
                return Err("Item nao encontrado na fila.".into());
            };
            j.status = JobStatus::Queued;
            j.phase_label = "Retomando na fila...".into();
            j.error = None;
            let snap = j.clone();
            self.persist_and_emit(&guard);
            snap
        };

        self.spawn_worker(updated.id.clone(), ytdlp, ffmpeg, ytdlp_args, updated.request.clone())
            .await;
        Ok(updated)
    }

    pub async fn resume_all_paused(&self) -> usize {
        let ids: Vec<String> = {
            let guard = self.jobs.lock().await;
            guard
                .iter()
                .filter(|j| j.status == JobStatus::Paused)
                .map(|j| j.id.clone())
                .collect()
        };
        let mut count = 0;
        for id in ids {
            if self.resume_job(&id).await.is_ok() {
                count += 1;
            }
        }
        count
    }

    pub async fn retry_all_failed(&self) -> usize {
        let ids: Vec<String> = {
            let guard = self.jobs.lock().await;
            guard
                .iter()
                .filter(|j| matches!(j.status, JobStatus::Failed | JobStatus::Cancelled))
                .map(|j| j.id.clone())
                .collect()
        };
        let mut count = 0;
        for id in ids {
            if self.resume_job(&id).await.is_ok() {
                count += 1;
            }
        }
        count
    }

    async fn stop_job_with_status(&self, job_id: &str, target_status: JobStatus, label: &str) {
        if let Some(tx) = self.cancel_flags.lock().await.remove(job_id) {
            let _ = tx.send(());
        }
        let mut guard = self.jobs.lock().await;
        if let Some(job) = guard.iter_mut().find(|j| j.id == job_id) {
            if matches!(
                job.status,
                JobStatus::Queued | JobStatus::Downloading | JobStatus::PostProcessing
            ) {
                job.status = target_status;
                job.phase_label = label.into();
                job.speed.clear();
                job.eta.clear();
            }
        }
        let snapshot = guard.clone();
        drop(guard);
        self.persist_and_emit(&snapshot);
    }

    pub async fn enqueue(
        &self,
        mut request: DownloadRequest,
        title_hint: Option<String>,
        uploader_hint: Option<String>,
        thumbnail_hint: Option<String>,
    ) -> Result<DownloadJob, String> {
        let analyzed = analyze_url(&request.url)?;
        request.url = analyzed.normalized.clone();

        if request.output_dir.trim().is_empty() {
            return Err("Pasta de destino nao informada.".into());
        }
        std::fs::create_dir_all(&request.output_dir)
            .map_err(|e| format!("Nao foi possivel acessar/criar a pasta de destino: {e}"))?;

        let ytdlp = resolve_ytdlp()
            .ok_or_else(|| "yt-dlp nao encontrado. Instale na aba 'Doctor & Deps'.".to_string())?;
        let ffmpeg = resolve_ffmpeg();
        let js_runtime = resolve_js_runtime();
        let archive = archive_file_path();

        let ytdlp_args = build_ytdlp_args(
            &request,
            ffmpeg.as_deref(),
            Some(archive.as_path()),
            js_runtime.as_ref(),
        )?;

        let id = Uuid::new_v4().to_string();
        let job = DownloadJob {
            id: id.clone(),
            url: analyzed.normalized,
            title: title_hint.unwrap_or_else(|| "Preparando midia...".into()),
            uploader: uploader_hint.unwrap_or_else(|| analyzed.platform_label.clone()),
            thumbnail: thumbnail_hint,
            platform: analyzed.platform,
            platform_label: analyzed.platform_label,
            preset: request.preset,
            output_dir: request.output_dir.clone(),
            status: JobStatus::Queued,
            phase_label: "Na fila".into(),
            percent: 0.0,
            speed: String::new(),
            eta: String::new(),
            downloaded: String::new(),
            total: String::new(),
            final_file: None,
            error: None,
            created_at: Utc::now(),
            request: request.clone(),
        };

        {
            let mut guard = self.jobs.lock().await;
            guard.insert(0, job.clone());
            self.persist_and_emit(&guard);
        }

        self.spawn_worker(id, ytdlp, ffmpeg, ytdlp_args, request).await;
        Ok(job)
    }

    pub async fn retry_job(&self, job_id: &str) -> Result<DownloadJob, String> {
        self.resume_job(job_id).await
    }

    async fn spawn_worker(
        &self,
        id: String,
        ytdlp: PathBuf,
        ffmpeg: Option<PathBuf>,
        ytdlp_args: Vec<String>,
        request: DownloadRequest,
    ) {
        let (cancel_tx, cancel_rx) = tokio::sync::oneshot::channel();
        self.cancel_flags.lock().await.insert(id.clone(), cancel_tx);

        let jobs_arc = Arc::clone(&self.jobs);
        let cancel_map = Arc::clone(&self.cancel_flags);
        let sem = self.semaphore.lock().await.1.clone();
        let emitter = Arc::clone(&self.emitter);

        tokio::spawn(async move {
            run_job_task(
                id,
                ytdlp,
                ffmpeg,
                ytdlp_args,
                request,
                jobs_arc,
                cancel_map,
                sem,
                cancel_rx,
                emitter,
            )
            .await;
        });
    }

    fn persist_and_emit(&self, jobs: &[DownloadJob]) {
        let _ = save_queue_to(&queue_file_path(), jobs);
        if let Ok(val) = serde_json::to_value(jobs) {
            (self.emitter)("queue-updated", val);
        }
    }
}

fn persist_and_emit_static(emitter: &EmitFn, jobs: &[DownloadJob]) {
    let _ = save_queue_to(&queue_file_path(), jobs);
    if let Ok(val) = serde_json::to_value(jobs) {
        (emitter)("queue-updated", val);
    }
}

fn emit_log(emitter: &EmitFn, job_id: Option<&str>, level: &str, text: String) {
    let ev = LogEvent {
        job_id: job_id.map(|s| s.to_string()),
        timestamp: Utc::now().format("%H:%M:%S").to_string(),
        level: level.to_string(),
        text,
    };
    if let Ok(val) = serde_json::to_value(ev) {
        (emitter)("log-line", val);
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_job_task(
    job_id: String,
    ytdlp_bin: PathBuf,
    ffmpeg_bin: Option<PathBuf>,
    ytdlp_args: Vec<String>,
    request: DownloadRequest,
    jobs: Arc<Mutex<Vec<DownloadJob>>>,
    cancel_map: Arc<Mutex<HashMap<String, tokio::sync::oneshot::Sender<()>>>>,
    semaphore: Arc<Semaphore>,
    mut cancel_rx: tokio::sync::oneshot::Receiver<()>,
    emitter: EmitFn,
) {
    let permit = tokio::select! {
        p = semaphore.acquire_owned() => match p {
            Ok(p) => p,
            Err(_) => return,
        },
        _ = &mut cancel_rx => {
            return;
        }
    };

    {
        let mut guard = jobs.lock().await;
        if let Some(j) = guard.iter_mut().find(|j| j.id == job_id) {
            if matches!(j.status, JobStatus::Cancelled | JobStatus::Paused) {
                return;
            }
            j.status = JobStatus::Downloading;
            j.phase_label = "Baixando...".into();
        }
        persist_and_emit_static(&emitter, &guard);
    }

    emit_log(
        &emitter,
        Some(&job_id),
        "cmd",
        format!("> {} {}", ytdlp_bin.display(), ytdlp_args.join(" ")),
    );

    let mut cmd = tokio::process::Command::new(&ytdlp_bin);
    configure_tokio_command(&mut cmd);
    cmd.args(&ytdlp_args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            finalize_failure(
                &job_id,
                FriendlyError {
                    title: "Nao foi possivel iniciar o yt-dlp".into(),
                    message: e.to_string(),
                    suggestion: "Verifique a instalacao na aba 'Doctor & Deps'.".into(),
                },
                &jobs,
                &cancel_map,
                &emitter,
            )
            .await;
            drop(permit);
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let jobs_out = Arc::clone(&jobs);
    let emitter_out = Arc::clone(&emitter);
    let job_id_out = job_id.clone();
    let final_file_holder: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let final_file_writer = Arc::clone(&final_file_holder);
    let skipped_by_archive = Arc::new(AtomicBool::new(false));
    let skipped_writer = Arc::clone(&skipped_by_archive);

    let stdout_task = tokio::spawn(async move {
        if let Some(out) = stdout {
            let mut reader = BufReader::new(out).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if let Some(prog) = parse_progress_line(&line) {
                    let mut guard = jobs_out.lock().await;
                    if let Some(j) = guard.iter_mut().find(|j| j.id == job_id_out) {
                        j.percent = prog.percent;
                        j.speed = prog.speed;
                        j.eta = prog.eta;
                        j.downloaded = prog.downloaded;
                        j.total = prog.total;
                        j.phase_label = format!("Baixando {:.1}%", prog.percent);
                    }
                    if let Ok(v) = serde_json::to_value(&*guard) {
                        (emitter_out)("queue-updated", v);
                    }
                } else if let Some(fp) = parse_final_file_line(&line) {
                    *final_file_writer.lock().await = Some(fp.clone());
                    emit_log(&emitter_out, Some(&job_id_out), "info", format!("Arquivo final: {fp}"));
                } else {
                    if line.contains("has already been recorded in the archive") {
                        skipped_writer.store(true, Ordering::Relaxed);
                    }
                    if line.contains("[Merger]")
                        || line.contains("[ExtractAudio]")
                        || line.contains("[EmbedThumbnail]")
                    {
                        let mut guard = jobs_out.lock().await;
                        if let Some(j) = guard.iter_mut().find(|j| j.id == job_id_out) {
                            j.status = JobStatus::PostProcessing;
                            j.phase_label = "Processando midia (FFmpeg)...".into();
                        }
                        if let Ok(v) = serde_json::to_value(&*guard) {
                            (emitter_out)("queue-updated", v);
                        }
                    }
                    emit_log(&emitter_out, Some(&job_id_out), "stdout", line);
                }
            }
        }
    });

    let stderr_buf = Arc::new(Mutex::new(String::new()));
    let stderr_buf_writer = Arc::clone(&stderr_buf);
    let emitter_err = Arc::clone(&emitter);
    let job_id_err = job_id.clone();

    let stderr_task = tokio::spawn(async move {
        if let Some(err) = stderr {
            let mut reader = BufReader::new(err).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                {
                    let mut buf = stderr_buf_writer.lock().await;
                    buf.push_str(&line);
                    buf.push('\n');
                }
                emit_log(&emitter_err, Some(&job_id_err), "stderr", line);
            }
        }
    });

    let exit_status = tokio::select! {
        res = child.wait() => Some(res),
        _ = &mut cancel_rx => {
            kill_process_tree(&mut child).await;
            None
        }
    };

    let _ = stdout_task.await;
    let _ = stderr_task.await;
    drop(permit);

    let Some(wait_res) = exit_status else {
        cancel_map.lock().await.remove(&job_id);
        emit_log(&emitter, Some(&job_id), "warn", "Processo interrompido (pausado ou cancelado).".into());
        return;
    };

    match wait_res {
        Ok(status) if status.success() => {
            let mut final_file = final_file_holder.lock().await.clone();
            let was_skipped = skipped_by_archive.load(Ordering::Relaxed) && final_file.is_none();

            if request.clip.export_gif && !was_skipped && !request.thumbnail_only {
                let is_audio_only = request.preset == PresetId::Music
                    || (request.preset == PresetId::Custom && request.container_mode == ContainerMode::AudioOnly);
                if is_audio_only {
                    emit_log(
                        &emitter,
                        Some(&job_id),
                        "warn",
                        "Exportacao de GIF ignorada porque o modo escolhido e Apenas Audio.".into(),
                    );
                } else if let (Some(src_str), Some(ff)) = (final_file.as_deref(), ffmpeg_bin.as_ref()) {
                    let src_path = PathBuf::from(src_str);
                    if src_path.is_file() {
                        {
                            let mut guard = jobs.lock().await;
                            if let Some(j) = guard.iter_mut().find(|j| j.id == job_id) {
                                j.status = JobStatus::PostProcessing;
                                j.phase_label = "Gerando GIF otimizado (FFmpeg)...".into();
                            }
                            if let Ok(v) = serde_json::to_value(&*guard) {
                                (emitter)("queue-updated", v);
                            }
                        }
                        let gif_path = src_path.with_extension("gif");
                        let gif_args = build_gif_ffmpeg_args(
                            &src_path,
                            &gif_path,
                            request.clip.gif_fps,
                            request.clip.gif_width,
                        );
                        emit_log(
                            &emitter,
                            Some(&job_id),
                            "cmd",
                            format!("> {} {}", ff.display(), gif_args.join(" ")),
                        );
                        let mut gif_cmd = tokio::process::Command::new(ff);
                        configure_tokio_command(&mut gif_cmd);
                        match gif_cmd.args(&gif_args).output().await {
                            Ok(gif_out) if gif_out.status.success() => {
                                final_file = Some(gif_path.to_string_lossy().to_string());
                                emit_log(
                                    &emitter,
                                    Some(&job_id),
                                    "info",
                                    format!("GIF gerado com sucesso: {}", gif_path.display()),
                                );
                            }
                            Ok(gif_out) => {
                                let err_line = String::from_utf8_lossy(&gif_out.stderr);
                                emit_log(
                                    &emitter,
                                    Some(&job_id),
                                    "warn",
                                    format!("Falha ao converter para GIF (video original mantido): {}", err_line.trim()),
                                );
                            }
                            Err(e) => {
                                emit_log(
                                    &emitter,
                                    Some(&job_id),
                                    "warn",
                                    format!("Nao foi possivel executar FFmpeg para gerar GIF: {e}"),
                                );
                            }
                        }
                    }
                }
            }

            let (history_snapshot, completed_job_snapshot) = {
                let mut guard = jobs.lock().await;
                let mut hist_entry = None;
                let mut done_job = None;
                if let Some(j) = guard.iter_mut().find(|j| j.id == job_id) {
                    j.status = JobStatus::Completed;
                    j.percent = 100.0;
                    j.speed.clear();
                    j.eta.clear();
                    j.phase_label = if was_skipped {
                        "Ja baixado antes (ignorado pelo Archive)".into()
                    } else if request.thumbnail_only {
                        "Capa salva com sucesso".into()
                    } else {
                        "Concluido".into()
                    };
                    j.final_file = final_file.clone();
                    if let Some(fp) = final_file.as_deref() {
                        if j.title == "Preparando midia..." {
                            if let Some(stem) = PathBuf::from(fp).file_stem() {
                                j.title = stem.to_string_lossy().to_string();
                            }
                        }
                    }
                    done_job = Some(j.clone());
                    if !was_skipped {
                        hist_entry = Some(HistoryEntry::new(
                            j.url.clone(),
                            j.title.clone(),
                            j.uploader.clone(),
                            j.platform,
                            j.preset,
                            j.output_dir.clone(),
                            final_file,
                            "completed".into(),
                            j.request.playlist_mode == super::presets::PlaylistMode::FullPlaylist,
                        ));
                    }
                }
                persist_and_emit_static(&emitter, &guard);
                (hist_entry, done_job)
            };

            if let Some(done) = completed_job_snapshot {
                if let Ok(v) = serde_json::to_value(&done) {
                    (emitter)("download-completed", v);
                }
            }

            if let Some(entry) = history_snapshot {
                if let Ok(updated) = append_history_to(&history_file_path(), entry) {
                    if let Ok(v) = serde_json::to_value(updated) {
                        (emitter)("history-updated", v);
                    }
                }
            }
            cancel_map.lock().await.remove(&job_id);
        }
        Ok(_) => {
            let err_text = stderr_buf.lock().await.clone();
            let friendly = diagnose_ytdlp_error(&err_text);
            finalize_failure(&job_id, friendly, &jobs, &cancel_map, &emitter).await;
        }
        Err(e) => {
            finalize_failure(
                &job_id,
                FriendlyError {
                    title: "Erro ao aguardar processo".into(),
                    message: e.to_string(),
                    suggestion: "Tente novamente.".into(),
                },
                &jobs,
                &cancel_map,
                &emitter,
            )
            .await;
        }
    }
}

async fn kill_process_tree(child: &mut tokio::process::Child) {
    #[cfg(windows)]
    {
        if let Some(pid) = child.id() {
            let mut tk = tokio::process::Command::new("taskkill");
            configure_tokio_command(&mut tk);
            let _ = tk.args(["/PID", &pid.to_string(), "/T", "/F"]).status().await;
        }
    }
    let _ = child.kill().await;
}

async fn finalize_failure(
    job_id: &str,
    friendly: FriendlyError,
    jobs: &Arc<Mutex<Vec<DownloadJob>>>,
    cancel_map: &Arc<Mutex<HashMap<String, tokio::sync::oneshot::Sender<()>>>>,
    emitter: &EmitFn,
) {
    emit_log(
        emitter,
        Some(job_id),
        "error",
        format!("{}: {}", friendly.title, friendly.message),
    );
    let mut guard = jobs.lock().await;
    if let Some(j) = guard.iter_mut().find(|j| j.id == job_id) {
        j.status = JobStatus::Failed;
        j.phase_label = friendly.title.clone();
        j.speed.clear();
        j.eta.clear();
        j.error = Some(friendly);
    }
    persist_and_emit_static(emitter, &guard);
    cancel_map.lock().await.remove(job_id);
}
