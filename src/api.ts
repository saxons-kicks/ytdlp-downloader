import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ActionMessage,
  AnalyzedUrl,
  AppConfig,
  CleanupCategory,
  CleanupDeleteResult,
  CleanupScanResult,
  DoctorReport,
  DownloadJob,
  DownloadRequest,
  HistoryEntry,
  LogEvent,
  MediaPreview,
  MediaToolRequest,
  MediaToolResult,
  PresetDefinition,
} from "./types";

export const api = {
  getConfig: () => invoke<AppConfig>("get_config"),
  saveConfig: (config: AppConfig) => invoke<AppConfig>("save_config", { config }),
  getPresets: () => invoke<PresetDefinition[]>("get_presets"),
  analyzeUrl: (url: string) => invoke<AnalyzedUrl>("analyze_url_cmd", { url }),
  extractBatchUrls: (rawText: string) => invoke<AnalyzedUrl[]>("extract_batch_urls_cmd", { rawText }),
  probeUrl: (url: string) => invoke<MediaPreview>("probe_url", { url }),
  previewCommand: (request: DownloadRequest) => invoke<string>("preview_command", { request }),
  enqueueDownload: (
    request: DownloadRequest,
    hints?: { title?: string; uploader?: string; thumbnail?: string | null },
  ) =>
    invoke<DownloadJob>("enqueue_download", {
      request,
      titleHint: hints?.title ?? null,
      uploaderHint: hints?.uploader ?? null,
      thumbnailHint: hints?.thumbnail ?? null,
    }),
  enqueueBatch: (urls: string[], baseRequest: DownloadRequest) =>
    invoke<DownloadJob[]>("enqueue_batch", { urls, baseRequest }),
  listQueue: () => invoke<DownloadJob[]>("list_queue"),
  cancelJob: (jobId: string) => invoke<void>("cancel_job", { jobId }),
  pauseJob: (jobId: string) => invoke<void>("pause_job", { jobId }),
  resumeJob: (jobId: string) => invoke<DownloadJob>("resume_job", { jobId }),
  pauseAllJobs: () => invoke<DownloadJob[]>("pause_all_jobs"),
  resumeAllPausedJobs: () => invoke<number>("resume_all_paused_jobs"),
  retryAllFailedJobs: () => invoke<number>("retry_all_failed_jobs"),
  retryJob: (jobId: string) => invoke<DownloadJob>("retry_job", { jobId }),
  removeJob: (jobId: string) => invoke<DownloadJob[]>("remove_job", { jobId }),
  clearFinishedJobs: () => invoke<DownloadJob[]>("clear_finished_jobs"),
  getHistory: () => invoke<HistoryEntry[]>("get_history"),
  deleteHistoryItem: (id: string) => invoke<HistoryEntry[]>("delete_history_item", { id }),
  clearHistory: () => invoke<void>("clear_history"),
  scanCleanup: (directory: string, category: CleanupCategory) =>
    invoke<CleanupScanResult>("scan_cleanup", { directory, category }),
  executeCleanup: (directory: string, paths: string[], useTrash: boolean) =>
    invoke<CleanupDeleteResult>("execute_cleanup_cmd", { directory, paths, useTrash }),
  runDoctor: () => invoke<DoctorReport>("run_doctor_cmd"),
  installYtdlp: () => invoke<ActionMessage>("install_ytdlp_cmd"),
  installFfmpeg: () => invoke<ActionMessage>("install_ffmpeg_cmd"),
  runMediaTool: (request: MediaToolRequest) => invoke<MediaToolResult>("run_media_tool_cmd", { request }),
  pickFolder: (initialDir?: string) => invoke<string | null>("pick_folder", { initialDir: initialDir ?? null }),
  pickMediaFile: (initialDir?: string) => invoke<string | null>("pick_media_file", { initialDir: initialDir ?? null }),
  pickBatchTxtFile: () => invoke<AnalyzedUrl[] | null>("pick_batch_txt_file"),
  exportBackupJson: () => invoke<string | null>("export_backup_json"),
  importBackupJson: () => invoke<AppConfig | null>("import_backup_json"),
  readClipboardMediaUrl: () => invoke<AnalyzedUrl | null>("read_clipboard_media_url"),
  copyToClipboard: (text: string) => invoke<void>("copy_to_clipboard", { text }),
  clearDownloadArchive: () => invoke<string>("clear_download_archive"),
  openPathInOs: (path: string) => invoke<void>("open_path_in_os", { path }),
  revealInFolder: (path: string) => invoke<void>("reveal_in_folder", { path }),
  getInitialCliUrl: () => invoke<string | null>("get_initial_cli_url"),

  onQueueUpdated: (cb: (jobs: DownloadJob[]) => void): Promise<UnlistenFn> =>
    listen<DownloadJob[]>("queue-updated", (e) => cb(e.payload)),
  onLogLine: (cb: (log: LogEvent) => void): Promise<UnlistenFn> =>
    listen<LogEvent>("log-line", (e) => cb(e.payload)),
  onHistoryUpdated: (cb: (entries: HistoryEntry[]) => void): Promise<UnlistenFn> =>
    listen<HistoryEntry[]>("history-updated", (e) => cb(e.payload)),
  onClipboardDetected: (cb: (url: AnalyzedUrl) => void): Promise<UnlistenFn> =>
    listen<AnalyzedUrl>("clipboard-url-detected", (e) => cb(e.payload)),
  onDownloadCompleted: (cb: (job: DownloadJob) => void): Promise<UnlistenFn> =>
    listen<DownloadJob>("download-completed", (e) => cb(e.payload)),
};
