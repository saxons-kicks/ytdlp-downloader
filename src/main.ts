import "./styles.css";
import { api } from "./api";
import { presetDescription, presetName, t, themeDisplayName, type I18nKey } from "./i18n";
import type {
  AnalyzedUrl,
  AppConfig,
  AudioFormat,
  CleanupCategory,
  CleanupScanResult,
  ClipSpec,
  ContainerMode,
  CookiesBrowser,
  DoctorReport,
  DownloadJob,
  DownloadRequest,
  FilenameTemplatePreset,
  FolderOrganization,
  HistoryEntry,
  LanguageCode,
  LogEvent,
  MediaPreview,
  MediaToolOp,
  MediaToolResult,
  PlaylistMode,
  PresetDefinition,
  PresetId,
  ResolutionCap,
  ThemeName,
  UserPreset,
} from "./types";
import {
  addSecondsToTimestamp,
  computeHistoryStats,
  escapeHtml,
  formatBytes,
  formatDateShort,
  formatDuration,
  isSafeHttpUrl,
  isValidPlaylistRange,
  isValidTimestampInput,
  platformAccent,
  playCompletionChime,
} from "./utils";

type TabId = "download" | "queue" | "studio" | "history" | "cleanup" | "doctor" | "settings";
type QueueFilter = "all" | "active" | "paused" | "completed" | "failed";
type LogFilter = "all" | "cmd" | "error";

const ALL_SPONSOR_CAT_IDS = [
  "sponsor",
  "intro",
  "outro",
  "selfpromo",
  "interaction",
  "preview",
  "music_offtopic",
] as const;

const ICONS: Record<TabId, string> = {
  download: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 3v12m0 0l-4-4m4 4l4-4M4 19h16"/></svg>`,
  queue: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 6h16M4 12h16M4 18h10"/></svg>`,
  studio: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg>`,
  history: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></svg>`,
  cleanup: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 6h18M8 6V4h8v2m-9 4v9m5-9v9m5-9v9M5 6l1 14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2l1-14"/></svg>`,
  doctor: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg>`,
  settings: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09c-.66 0-1.25.4-1.51 1z"/></svg>`,
};

interface UiState {
  tab: TabId;
  config: AppConfig | null;
  presets: PresetDefinition[];
  jobs: DownloadJob[];
  history: HistoryEntry[];
  logs: LogEvent[];
  logExpanded: boolean;
  logFilter: LogFilter;
  logSearch: string;
  toast: string | null;
  showShortcutsModal: boolean;
  commandXrayText: string | null;

  urlInput: string;
  batchMode: boolean;
  batchInput: string;
  analyzedUrl: AnalyzedUrl | null;
  preview: MediaPreview | null;
  probing: boolean;
  showStreamsTable: boolean;
  formatIdOverride: string;
  clipboardSuggestion: AnalyzedUrl | null;

  selectedPreset: PresetId;
  activeUserPresetId: string | null;
  newPresetName: string;
  containerMode: ContainerMode;
  resolution: ResolutionCap;
  audioFormat: AudioFormat;
  playlistMode: PlaylistMode;
  playlistItems: string;
  playlistSubfolder: boolean;
  clip: ClipSpec;
  showClipPanel: boolean;

  queueFilter: QueueFilter;

  toolInputPath: string;
  toolOperation: MediaToolOp;
  toolAudioFormat: AudioFormat;
  toolStart: string;
  toolEnd: string;
  toolGifFps: number;
  toolGifWidth: number;
  toolBusy: boolean;
  toolResult: MediaToolResult | null;

  historySearch: string;
  historyPlatform: string;

  cleanupDir: string;
  cleanupCategory: CleanupCategory;
  cleanupScan: CleanupScanResult | null;
  cleanupSelected: Set<string>;
  cleanupUseTrash: boolean;
  cleanupConfirmOpen: boolean;

  doctor: DoctorReport | null;
  doctorBusy: string | null;
}

const state: UiState = {
  tab: "download",
  config: null,
  presets: [],
  jobs: [],
  history: [],
  logs: [],
  logExpanded: false,
  logFilter: "all",
  logSearch: "",
  toast: null,
  showShortcutsModal: false,
  commandXrayText: null,

  urlInput: "",
  batchMode: false,
  batchInput: "",
  analyzedUrl: null,
  preview: null,
  probing: false,
  showStreamsTable: false,
  formatIdOverride: "",
  clipboardSuggestion: null,

  selectedPreset: "whatsapp",
  activeUserPresetId: null,
  newPresetName: "",
  containerMode: "mp4_compatible",
  resolution: "fhd1080",
  audioFormat: "mp3",
  playlistMode: "single_only",
  playlistItems: "",
  playlistSubfolder: true,
  clip: {
    enabled: false,
    startTime: "",
    endTime: "",
    splitChapters: false,
    exportGif: false,
    gifFps: 12,
    gifWidth: 480,
  },
  showClipPanel: false,

  queueFilter: "all",

  toolInputPath: "",
  toolOperation: "compress_whatsapp",
  toolAudioFormat: "mp3",
  toolStart: "",
  toolEnd: "",
  toolGifFps: 12,
  toolGifWidth: 480,
  toolBusy: false,
  toolResult: null,

  historySearch: "",
  historyPlatform: "all",

  cleanupDir: "",
  cleanupCategory: "temporaries",
  cleanupScan: null,
  cleanupSelected: new Set(),
  cleanupUseTrash: true,
  cleanupConfirmOpen: false,

  doctor: null,
  doctorBusy: null,
};

function currentLang(): LanguageCode {
  return state.config?.language === "pt-BR" ? "pt-BR" : "en";
}

function tr(key: I18nKey, params?: Record<string, string | number>): string {
  return t(currentLang(), key, params);
}

let toastTimer: number | null = null;
function updateToastDom() {
  const slot = document.getElementById("toast-slot");
  if (!slot) return;
  slot.innerHTML = state.toast ? `<div class="toast">${escapeHtml(state.toast)}</div>` : "";
}

function showToast(msg: string) {
  state.toast = msg;
  if (document.getElementById("toast-slot")) {
    updateToastDom();
  } else {
    render();
  }
  if (toastTimer !== null) window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    state.toast = null;
    updateToastDom();
  }, 4200);
}

function applyTheme(theme: ThemeName) {
  document.documentElement.setAttribute("data-theme", theme);
}

function applyLanguage(lang: LanguageCode) {
  document.documentElement.setAttribute("lang", lang);
}

function cycleTheme(current: ThemeName): ThemeName {
  if (current === "dark") return "midnight";
  if (current === "midnight") return "light";
  return "dark";
}

function buildCurrentRequest(overrideUrl?: string, thumbnailOnly = false): DownloadRequest {
  const cfg = state.config!;
  return {
    url: overrideUrl ?? state.urlInput.trim(),
    outputDir: cfg.outputDir,
    preset: state.selectedPreset,
    containerMode: state.containerMode,
    resolution: state.resolution,
    audioFormat: state.audioFormat,
    playlistMode: state.playlistMode,
    playlistItems: state.playlistItems.trim() || null,
    playlistSubfolder: state.playlistSubfolder,
    sponsorBlock: cfg.sponsorBlock,
    sponsorBlockCategories: cfg.sponsorBlockCategories,
    subtitles: cfg.subtitles,
    autoSubtitles: cfg.autoSubtitles,
    keepExternalSrt: cfg.keepExternalSrt,
    subtitleLangs: cfg.subtitleLangs,
    embedMetadata: cfg.embedMetadata,
    useDownloadArchive: cfg.useDownloadArchive,
    cookiesBrowser: cfg.cookiesBrowser,
    restrictFilenames: cfg.restrictFilenames,
    filenameTemplate: cfg.filenameTemplate,
    customFilenameTemplate: cfg.customFilenameTemplate,
    folderOrganization: cfg.folderOrganization,
    rateLimit: cfg.rateLimit,
    proxyUrl: cfg.proxyUrl,
    formatIdOverride: state.formatIdOverride.trim() || null,
    thumbnailOnly,
    clip: { ...state.clip },
  };
}

async function handleUrlChanged(raw: string) {
  state.urlInput = raw;
  state.preview = null;
  state.formatIdOverride = "";
  if (!raw.trim()) {
    state.analyzedUrl = null;
    render();
    return;
  }
  try {
    const analyzed = await api.analyzeUrl(raw);
    state.analyzedUrl = analyzed;
    if (analyzed.isPlaylist && state.config) {
      state.playlistMode =
        state.config.playlistMode === "full_playlist" ? "full_playlist" : "single_only";
    } else {
      state.playlistMode = "single_only";
    }
  } catch {
    state.analyzedUrl = null;
  }
  render();
}

async function handleProbe() {
  const target = state.urlInput.trim();
  if (!target) {
    showToast(tr("toast.pasteFirst"));
    return;
  }
  state.probing = true;
  render();
  try {
    const preview = await api.probeUrl(target);
    state.preview = preview;
    state.analyzedUrl = {
      normalized: preview.url,
      platform: preview.platform,
      platformLabel: preview.platformLabel,
      isPlaylist: preview.isPlaylist,
      host: new URL(preview.url).host,
    };
    showToast(tr("toast.detected", { title: preview.title }));
  } catch (err) {
    showToast(String(err));
  } finally {
    state.probing = false;
    render();
  }
}

async function handleStartDownload(thumbnailOnly = false) {
  if (!state.config) return;

  if (state.batchMode && !thumbnailOnly) {
    const extracted = await api.extractBatchUrls(state.batchInput);
    if (extracted.length === 0) {
      showToast(tr("toast.noBatchUrls"));
      return;
    }
    try {
      const req = buildCurrentRequest(extracted[0].normalized, false);
      const jobs = await api.enqueueBatch(
        extracted.map((e) => e.normalized),
        req,
      );
      showToast(tr("toast.batchAdded", { count: jobs.length }));
      state.batchInput = "";
      state.tab = "queue";
      render();
    } catch (err) {
      showToast(String(err));
    }
    return;
  }

  const target = state.urlInput.trim();
  if (!target) {
    showToast(tr("toast.pasteLink"));
    return;
  }
  if (!thumbnailOnly && (!isValidTimestampInput(state.clip.startTime) || !isValidTimestampInput(state.clip.endTime))) {
    showToast(tr("toast.badTime"));
    return;
  }
  if (!thumbnailOnly && !isValidPlaylistRange(state.playlistItems)) {
    showToast(tr("toast.badRange"));
    return;
  }

  try {
    const req = buildCurrentRequest(target, thumbnailOnly);
    await api.enqueueDownload(req, {
      title: thumbnailOnly ? `[Cover] ${state.preview?.title ?? "Thumbnail"}` : state.preview?.title,
      uploader: state.preview?.uploader,
      thumbnail: state.preview?.thumbnail,
    });
    showToast(thumbnailOnly ? tr("toast.thumbStarted") : tr("toast.enqueued"));
    state.tab = "queue";
    render();
  } catch (err) {
    showToast(String(err));
  }
}

async function handleShowCommandXray() {
  if (!state.config) return;
  const target = state.urlInput.trim() || "https://www.youtube.com/watch?v=EXAMPLE";
  try {
    state.commandXrayText = await api.previewCommand(buildCurrentRequest(target, false));
    render();
  } catch (err) {
    showToast(String(err));
  }
}

async function handleSaveUserPreset() {
  if (!state.config) return;
  const name = state.newPresetName.trim();
  if (!name) {
    showToast(tr("toast.presetNameReq"));
    return;
  }
  const preset: UserPreset = {
    id: `up_${Date.now()}`,
    name,
    badge: `${state.containerMode === "audio_only" ? state.audioFormat.toUpperCase() : state.resolution.toUpperCase()}`,
    containerMode: state.containerMode,
    resolution: state.resolution,
    audioFormat: state.audioFormat,
    sponsorBlock: state.config.sponsorBlock,
    subtitles: state.config.subtitles,
    embedMetadata: state.config.embedMetadata,
  };
  const updated = await api.saveConfig({
    ...state.config,
    userPresets: [preset, ...state.config.userPresets].slice(0, 20),
  });
  state.config = updated;
  state.newPresetName = "";
  state.activeUserPresetId = preset.id;
  showToast(tr("toast.presetSaved", { name }));
  render();
}

async function handleDeleteUserPreset(id: string) {
  if (!state.config) return;
  state.config = await api.saveConfig({
    ...state.config,
    userPresets: state.config.userPresets.filter((p) => p.id !== id),
  });
  if (state.activeUserPresetId === id) state.activeUserPresetId = null;
  showToast(tr("toast.presetDeleted"));
  render();
}

async function handlePickFolder(forCleanup = false) {
  const initial = forCleanup ? state.cleanupDir : state.config?.outputDir;
  const picked = await api.pickFolder(initial);
  if (!picked) return;
  if (forCleanup) {
    state.cleanupDir = picked;
    state.cleanupScan = null;
    state.cleanupSelected.clear();
  } else if (state.config) {
    state.config = await api.saveConfig({ ...state.config, outputDir: picked });
    if (!state.cleanupDir) state.cleanupDir = picked;
    showToast(tr("toast.folderUpdated", { dir: picked }));
  }
  render();
}

async function handleImportTxt() {
  try {
    const urls = await api.pickBatchTxtFile();
    if (!urls) return;
    state.batchMode = true;
    state.batchInput = urls.map((u) => u.normalized).join("\n");
    showToast(tr("toast.txtImported", { count: urls.length }));
    render();
  } catch (err) {
    showToast(String(err));
  }
}

async function handleRunCleanupScan() {
  const dir = state.cleanupDir || state.config?.outputDir || "";
  if (!dir) {
    showToast(tr("toast.pickCleanupDir"));
    return;
  }
  state.cleanupDir = dir;
  try {
    const res = await api.scanCleanup(dir, state.cleanupCategory);
    state.cleanupScan = res;
    state.cleanupSelected = new Set(res.files.map((f) => f.path));
    state.cleanupConfirmOpen = false;
    render();
  } catch (err) {
    showToast(String(err));
  }
}

async function handleConfirmCleanupDelete() {
  if (!state.cleanupScan || state.cleanupSelected.size === 0) return;
  try {
    const res = await api.executeCleanup(
      state.cleanupScan.directory,
      Array.from(state.cleanupSelected),
      state.cleanupUseTrash,
    );
    const modeLabel = res.usedTrash ? tr("cleanup.modeTrash") : tr("cleanup.modePerm");
    showToast(tr("toast.cleanupDone", { count: res.deletedCount, mode: modeLabel, size: formatBytes(res.freedBytes) }));
    state.cleanupConfirmOpen = false;
    await handleRunCleanupScan();
  } catch (err) {
    showToast(String(err));
  }
}

async function handleRunMediaTool() {
  if (!state.toolInputPath.trim()) {
    showToast(tr("toast.pickLocalMedia"));
    return;
  }
  state.toolBusy = true;
  state.toolResult = null;
  render();
  try {
    const res = await api.runMediaTool({
      inputPath: state.toolInputPath.trim(),
      outputDir: state.config?.outputDir ?? null,
      operation: state.toolOperation,
      audioFormat: state.toolAudioFormat,
      startTime: state.toolStart.trim(),
      endTime: state.toolEnd.trim(),
      gifFps: state.toolGifFps,
      gifWidth: state.toolGifWidth,
    });
    state.toolResult = res;
    showToast(tr("toast.ffmpegDone"));
    if (state.config?.soundOnComplete) playCompletionChime();
  } catch (err) {
    showToast(String(err));
  } finally {
    state.toolBusy = false;
    render();
  }
}

async function refreshDoctor(silent = false) {
  if (!silent) {
    state.doctorBusy = tr("doctor.loading");
    render();
  }
  try {
    state.doctor = await api.runDoctor();
  } catch (err) {
    if (!silent) showToast(String(err));
  } finally {
    state.doctorBusy = null;
    if (silent) {
      updateSidebarHealthDom();
    } else {
      render();
    }
  }
}

function renderSidebarHealthMarkup(): string {
  if (!state.doctor) return `<span style="color:var(--text-muted)">${escapeHtml(tr("sidebar.checking"))}</span>`;
  return `
    <span title="${escapeHtml(state.doctor.ytdlp.version ?? tr("doctor.missing"))}"><i class="dot ${state.doctor.ytdlp.found ? "on" : "err"}"></i>yt-dlp</span>
    <span title="${escapeHtml(state.doctor.ffmpeg.path ?? tr("doctor.missing"))}"><i class="dot ${state.doctor.ffmpeg.found ? "on" : "err"}"></i>FFmpeg</span>
    <span title="${escapeHtml(state.doctor.jsRuntime.name)}"><i class="dot ${state.doctor.jsRuntime.found ? "on" : "off"}"></i>JS</span>
  `;
}

function updateSidebarHealthDom() {
  const el = document.getElementById("sidebar-health-slot");
  if (el) el.innerHTML = renderSidebarHealthMarkup();
}

function renderDownloadTab(): string {
  const cfg = state.config!;
  const lang = currentLang();
  const presetCards = state.presets
    .map(
      (p) => `
      <button class="preset-card ${state.selectedPreset === p.id && !state.activeUserPresetId ? "selected" : ""}" data-preset="${p.id}">
        <div class="preset-top">
          <span class="preset-name">${escapeHtml(presetName(lang, p.id, p.name))}</span>
          <span class="pill">${escapeHtml(p.badge)}</span>
        </div>
        <span class="preset-desc">${escapeHtml(presetDescription(lang, p.id, p.description))}</span>
      </button>`,
    )
    .join("");

  const userPresetCards = cfg.userPresets
    .map(
      (up) => `
      <div class="preset-card ${state.activeUserPresetId === up.id ? "selected" : ""}" data-user-preset="${up.id}">
        <div class="preset-top">
          <span class="preset-name">${escapeHtml(up.name)}</span>
          <span style="display:flex;gap:4px;align-items:center;">
            <span class="pill ok">${escapeHtml(up.badge)}</span>
            <button class="btn btn-sm" data-del-user-preset="${up.id}" style="padding:1px 6px;font-size:11px;" title="${escapeHtml(tr("presets.deleteTitle"))}">x</button>
          </span>
        </div>
        <span class="preset-desc">${escapeHtml(tr("presets.userDesc", { mode: up.containerMode }))}</span>
      </div>`,
    )
    .join("");

  const clipBanner = state.clipboardSuggestion
    ? `
    <div class="banner">
      <div class="banner-text">
        <strong>${escapeHtml(tr("dl.clipDetected", { platform: state.clipboardSuggestion.platformLabel }))}</strong>
        ${escapeHtml(state.clipboardSuggestion.normalized)}
      </div>
      <div style="display:flex; gap:6px;">
        <button class="btn btn-primary btn-sm" id="btn-use-clip">${escapeHtml(tr("dl.useLink"))}</button>
        <button class="btn btn-sm" id="btn-dismiss-clip">${escapeHtml(tr("dl.dismiss"))}</button>
      </div>
    </div>`
    : "";

  const analyzedBadge = state.analyzedUrl
    ? `<span class="pill" style="background:${platformAccent(state.analyzedUrl.platform)}22;color:${platformAccent(state.analyzedUrl.platform)}">${escapeHtml(state.analyzedUrl.platformLabel)}${state.analyzedUrl.isPlaylist ? " • Playlist" : ""}</span>`
    : "";

  const totalDur = state.preview?.duration ?? 0;
  const chapterTimeline =
    state.preview && state.preview.chapters.length > 0 && totalDur > 0
      ? `<div class="chapter-timeline">
          ${state.preview.chapters
            .map((c, idx) => {
              const pct = Math.max(2, ((c.endTime - c.startTime) / totalDur) * 100);
              return `<button class="chapter-seg" style="width:${pct.toFixed(2)}%" data-chapter-idx="${idx}" title="${formatDuration(c.startTime)} - ${escapeHtml(c.title)}"></button>`;
            })
            .join("")}
        </div>`
      : "";

  const previewHtml = state.preview
    ? `
    <div class="card">
      <div class="card-title">
        <span>${escapeHtml(tr("preview.title"))}</span>
        <div style="display:flex;gap:6px;align-items:center;flex-wrap:wrap;">
          ${state.preview.formats.length > 0 ? `<button class="btn btn-sm" id="btn-toggle-streams">${escapeHtml(state.showStreamsTable ? tr("preview.hideStreams") : tr("preview.streamsBtn", { count: state.preview.formats.length }))}</button>` : ""}
          <button class="btn btn-sm" id="btn-dl-thumb">${escapeHtml(tr("preview.dlThumb"))}</button>
          <span class="pill" style="background:${platformAccent(state.preview.platform)}22;color:${platformAccent(state.preview.platform)}">${escapeHtml(state.preview.platformLabel)}</span>
        </div>
      </div>
      <div class="preview-card">
        ${
          isSafeHttpUrl(state.preview.thumbnail)
            ? `<img class="preview-thumb" src="${escapeHtml(state.preview.thumbnail!)}" alt="Thumbnail" />`
            : `<div class="preview-thumb" style="display:grid;place-items:center;color:var(--text-muted)">${escapeHtml(tr("preview.noThumb"))}</div>`
        }
        <div class="preview-meta">
          <h3>${escapeHtml(state.preview.title)}</h3>
          <div class="meta-row">
            <span>${escapeHtml(tr("preview.channel"))} <strong>${escapeHtml(state.preview.uploader)}</strong></span>
            <span>${escapeHtml(tr("preview.duration"))} <strong>${formatDuration(state.preview.duration)}</strong></span>
            ${state.preview.filesizeEstimate ? `<span>${escapeHtml(tr("preview.estSize"))} <strong>${formatBytes(state.preview.filesizeEstimate)}</strong></span>` : ""}
            ${state.preview.isPlaylist ? `<span class="pill warn">${escapeHtml(tr("preview.playlistCount", { count: state.preview.playlistCount }))}</span>` : ""}
          </div>
          ${
            state.preview.availableHeights.length > 0
              ? `<div class="meta-row">${escapeHtml(tr("preview.resolutions"))} ${state.preview.availableHeights
                  .slice(0, 6)
                  .map((h) => `<span class="pill">${h}p</span>`)
                  .join(" ")}</div>`
              : ""
          }
          ${
            state.formatIdOverride
              ? `<div class="meta-row"><span class="pill ok">${escapeHtml(tr("preview.lockedStream", { id: state.formatIdOverride }))}</span> <button class="btn btn-sm" id="btn-clear-fmt">${escapeHtml(tr("preview.clear"))}</button></div>`
              : ""
          }
          ${
            state.preview.chapters.length > 0
              ? `
              <div style="margin-top:6px;">
                <small style="color:var(--text-muted);display:block;">${escapeHtml(tr("preview.chaptersHint"))}</small>
                ${chapterTimeline}
                <div class="chips">
                  ${state.preview.chapters
                    .slice(0, 10)
                    .map(
                      (c, idx) =>
                        `<button class="chip" data-chapter-idx="${idx}">${formatDuration(c.startTime)} ${escapeHtml(c.title)}</button>`,
                    )
                    .join("")}
                </div>
              </div>`
              : ""
          }
          ${
            state.showStreamsTable && state.preview.formats.length > 0
              ? `
              <div style="margin-top:10px;">
                <small style="color:var(--text-muted);display:block;margin-bottom:6px;">${escapeHtml(tr("preview.streamsHint"))}</small>
                <div class="table-list">
                  ${state.preview.formats
                    .slice(0, 10)
                    .map(
                      (f) => `
                    <div class="file-row">
                      <span><strong>#${escapeHtml(f.formatId)}</strong> • ${escapeHtml(f.resolution)}${f.fps ? `@${f.fps}fps` : ""} • ${escapeHtml(f.ext)} • v:${escapeHtml(f.vcodec)} / a:${escapeHtml(f.acodec)}</span>
                      <span style="display:flex;align-items:center;gap:8px;">
                        <span style="color:var(--text-muted)">${formatBytes(f.filesize)}</span>
                        <button class="btn btn-sm" data-pick-format="${escapeHtml(f.acodec === "none" ? `${f.formatId}+bestaudio` : f.formatId)}">${escapeHtml(tr("preview.useStream"))}</button>
                      </span>
                    </div>`,
                    )
                    .join("")}
                </div>
              </div>`
              : ""
          }
          ${
            state.preview.playlistEntries.length > 0
              ? `
              <div style="margin-top:10px;">
                <small style="color:var(--text-muted);display:block;margin-bottom:6px;">${escapeHtml(tr("preview.playlistItemsHint"))}</small>
                <div class="table-list">
                  ${state.preview.playlistEntries
                    .slice(0, 5)
                    .map(
                      (item) =>
                        `<div class="file-row"><span>#${item.index} ${escapeHtml(item.title)}</span><span style="color:var(--text-muted)">${formatDuration(item.duration)}</span></div>`,
                    )
                    .join("")}
                </div>
              </div>`
              : ""
          }
        </div>
      </div>
    </div>`
    : "";

  const showPlaylistControls = Boolean(state.analyzedUrl?.isPlaylist || state.preview?.isPlaylist);

  return `
    <div class="page-header">
      <div>
        <h2>${escapeHtml(tr("dl.title"))}</h2>
        <p>${escapeHtml(tr("dl.subtitle"))}</p>
      </div>
      <div style="display:flex; gap:8px; flex-wrap:wrap;">
        <button class="btn btn-sm" id="btn-xray">${escapeHtml(tr("dl.xray"))}</button>
        <button class="btn btn-sm" id="btn-toggle-batch">${escapeHtml(state.batchMode ? tr("dl.modeSingle") : tr("dl.modeBatch"))}</button>
        <button class="btn btn-sm" id="btn-import-txt">${escapeHtml(tr("dl.importTxt"))}</button>
      </div>
    </div>

    ${clipBanner}

    <div class="card">
      <div class="card-title">
        <span>${escapeHtml(state.batchMode ? tr("dl.batchCardTitle") : tr("dl.singleCardTitle"))}</span>
        <span id="analyzed-badge-slot">${analyzedBadge}</span>
      </div>
      ${
        state.batchMode
          ? `
          <textarea id="batch-textarea" class="batch-area" placeholder="${escapeHtml(tr("dl.batchPlaceholder"))}">${escapeHtml(state.batchInput)}</textarea>
          <div style="margin-top:10px;display:flex;justify-content:flex-end;gap:8px;">
            <button class="btn btn-primary" id="btn-start-dl">${escapeHtml(tr("dl.enqueueAll"))}</button>
          </div>`
          : `
          <div class="input-row">
            <input id="url-input" class="url-input" type="text" value="${escapeHtml(state.urlInput)}" placeholder="${escapeHtml(tr("dl.urlPlaceholder"))}" />
            <button class="btn" id="btn-probe" ${state.probing ? "disabled" : ""}>${escapeHtml(state.probing ? tr("dl.probing") : tr("dl.preview"))}</button>
            <button class="btn btn-primary" id="btn-start-dl">${escapeHtml(tr("dl.downloadNow"))}</button>
          </div>`
      }

      <div style="margin-top:14px;display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
        <span style="font-size:12px;color:var(--text-muted);font-weight:600;">${escapeHtml(tr("dl.saveTo"))}</span>
        <code class="path-code">${escapeHtml(cfg.outputDir)}</code>
        <button class="btn btn-sm" id="btn-pick-folder">${escapeHtml(tr("dl.changeFolder"))}</button>
        <button class="btn btn-sm" id="btn-open-outdir">${escapeHtml(tr("dl.openFolder"))}</button>
      </div>
      ${
        cfg.recentDirs.length > 1
          ? `
          <div class="chips" style="margin-top:8px;">
            <span style="font-size:11.5px;color:var(--text-muted);align-self:center;">${escapeHtml(tr("dl.recent"))}</span>
            ${cfg.recentDirs
              .map(
                (dir) =>
                  `<button class="chip" data-recent-dir="${escapeHtml(dir)}">${escapeHtml(dir.split(/[\\/]/).filter(Boolean).pop() || dir)}</button>`,
              )
              .join("")}
          </div>`
          : ""
      }
    </div>

    ${previewHtml}

    <div class="card">
      <div class="card-title">
        <span>${escapeHtml(tr("presets.title"))}</span>
        <button class="btn btn-sm" id="btn-toggle-clip">${escapeHtml(state.showClipPanel ? tr("presets.hideClip") : tr("presets.showClip"))}</button>
      </div>
      <div class="preset-grid">${presetCards}${userPresetCards}</div>

      ${
        state.selectedPreset === "custom"
          ? `
          <div class="form-grid" style="margin-top:14px;padding-top:14px;border-top:1px solid var(--border);">
            <div class="field">
              <label>${escapeHtml(tr("custom.outputMode"))}</label>
              <select id="sel-container">
                <option value="mp4_compatible" ${state.containerMode === "mp4_compatible" ? "selected" : ""}>${escapeHtml(tr("custom.mp4"))}</option>
                <option value="mkv_original" ${state.containerMode === "mkv_original" ? "selected" : ""}>${escapeHtml(tr("custom.mkv"))}</option>
                <option value="audio_only" ${state.containerMode === "audio_only" ? "selected" : ""}>${escapeHtml(tr("custom.audioOnly"))}</option>
                <option value="video_only" ${state.containerMode === "video_only" ? "selected" : ""}>${escapeHtml(tr("custom.videoOnly"))}</option>
              </select>
            </div>
            <div class="field">
              <label>${escapeHtml(tr("custom.maxRes"))}</label>
              <select id="sel-resolution">
                <option value="best" ${state.resolution === "best" ? "selected" : ""}>${escapeHtml(tr("custom.resBest"))}</option>
                <option value="uhd2160" ${state.resolution === "uhd2160" ? "selected" : ""}>2160p (4K)</option>
                <option value="qhd1440" ${state.resolution === "qhd1440" ? "selected" : ""}>1440p (2K)</option>
                <option value="fhd1080" ${state.resolution === "fhd1080" ? "selected" : ""}>1080p (Full HD)</option>
                <option value="hd720" ${state.resolution === "hd720" ? "selected" : ""}>720p (HD)</option>
                <option value="sd480" ${state.resolution === "sd480" ? "selected" : ""}>480p (SD)</option>
              </select>
            </div>
            <div class="field">
              <label>${escapeHtml(tr("custom.audioFormat"))}</label>
              <select id="sel-audio">
                <option value="mp3" ${state.audioFormat === "mp3" ? "selected" : ""}>MP3</option>
                <option value="m4a" ${state.audioFormat === "m4a" ? "selected" : ""}>M4A (AAC)</option>
                <option value="opus" ${state.audioFormat === "opus" ? "selected" : ""}>Opus</option>
                <option value="flac" ${state.audioFormat === "flac" ? "selected" : ""}>FLAC (Lossless)</option>
                <option value="wav" ${state.audioFormat === "wav" ? "selected" : ""}>WAV</option>
              </select>
            </div>
          </div>
          <div class="input-row" style="margin-top:12px;">
            <input id="inp-new-preset" type="text" value="${escapeHtml(state.newPresetName)}" placeholder="${escapeHtml(tr("presets.savePlaceholder"))}" style="flex:1;" />
            <button class="btn btn-sm" id="btn-save-user-preset">${escapeHtml(tr("presets.saveBtn"))}</button>
          </div>`
          : ""
      }

      ${
        showPlaylistControls
          ? `
          <div class="form-grid" style="margin-top:14px;padding-top:14px;border-top:1px solid var(--border);">
            <div class="field">
              <label>${escapeHtml(tr("pl.behavior"))}</label>
              <select id="sel-pl-mode">
                <option value="single_only" ${state.playlistMode !== "full_playlist" ? "selected" : ""}>${escapeHtml(tr("pl.single"))}</option>
                <option value="full_playlist" ${state.playlistMode === "full_playlist" ? "selected" : ""}>${escapeHtml(tr("pl.full"))}</option>
              </select>
            </div>
            <div class="field">
              <label>${escapeHtml(tr("pl.range"))}</label>
              <input id="inp-pl-items" type="text" value="${escapeHtml(state.playlistItems)}" placeholder="${escapeHtml(tr("pl.allItems"))}" ${state.playlistMode !== "full_playlist" ? "disabled" : ""} />
            </div>
            <div class="toggle-row">
              <div><strong>${escapeHtml(tr("pl.subfolder"))}</strong><small>${escapeHtml(tr("pl.subfolderHint"))}</small></div>
              <input id="chk-pl-sub" type="checkbox" ${state.playlistSubfolder ? "checked" : ""} />
            </div>
          </div>`
          : ""
      }

      ${
        state.showClipPanel
          ? `
          <div style="margin-top:14px;padding-top:14px;border-top:1px solid var(--border);">
            <div class="form-grid">
              <div class="toggle-row">
                <div><strong>${escapeHtml(tr("clip.enable"))}</strong><small>${escapeHtml(tr("clip.enableHint"))}</small></div>
                <input id="chk-clip-on" type="checkbox" ${state.clip.enabled ? "checked" : ""} />
              </div>
              <div class="field">
                <label>${escapeHtml(tr("clip.start"))}</label>
                <input id="inp-clip-start" type="text" value="${escapeHtml(state.clip.startTime)}" placeholder="00:15" />
              </div>
              <div class="field">
                <label>${escapeHtml(tr("clip.end"))}</label>
                <div style="display:flex;gap:4px;">
                  <input id="inp-clip-end" type="text" value="${escapeHtml(state.clip.endTime)}" placeholder="00:45" style="flex:1;min-width:85px;" />
                  <button class="btn btn-sm" data-clip-delta="15">+15s</button>
                  <button class="btn btn-sm" data-clip-delta="30">+30s</button>
                  <button class="btn btn-sm" data-clip-delta="60">+60s</button>
                </div>
              </div>
              <div class="toggle-row">
                <div><strong>${escapeHtml(tr("clip.split"))}</strong><small>${escapeHtml(tr("clip.splitHint"))}</small></div>
                <input id="chk-split-ch" type="checkbox" ${state.clip.splitChapters ? "checked" : ""} />
              </div>
              <div class="toggle-row">
                <div><strong>${escapeHtml(tr("clip.gif"))}</strong><small>${escapeHtml(tr("clip.gifHint"))}</small></div>
                <input id="chk-gif" type="checkbox" ${state.clip.exportGif ? "checked" : ""} />
              </div>
              <div class="field">
                <label>${escapeHtml(tr("clip.gifDims"))}</label>
                <div style="display:flex;gap:6px;">
                  <input id="inp-gif-fps" type="number" min="5" max="30" value="${state.clip.gifFps}" style="width:76px;" />
                  <input id="inp-gif-width" type="number" min="240" max="1280" value="${state.clip.gifWidth}" style="flex:1;" />
                </div>
              </div>
            </div>
          </div>`
          : ""
      }
    </div>
  `;
}

function renderQueueCardsMarkup(): string {
  const filtered = state.jobs.filter((j) => {
    if (state.queueFilter === "active") {
      return j.status === "queued" || j.status === "downloading" || j.status === "post_processing";
    }
    if (state.queueFilter === "paused") return j.status === "paused";
    if (state.queueFilter === "completed") return j.status === "completed";
    if (state.queueFilter === "failed") return j.status === "failed" || j.status === "cancelled";
    return true;
  });

  return filtered.length === 0
    ? `<div class="card empty-state">${escapeHtml(tr("queue.empty"))}</div>`
    : `<div class="job-list">
        ${filtered
          .map((j) => {
            const statusClass =
              j.status === "completed"
                ? "ok"
                : j.status === "failed"
                  ? "err"
                  : j.status === "cancelled" || j.status === "paused"
                    ? "warn"
                    : "";
            const fillClass =
              j.status === "completed"
                ? "done"
                : j.status === "failed"
                  ? "fail"
                  : j.status === "paused"
                    ? "paused"
                    : "";
            const isActive =
              j.status === "queued" || j.status === "downloading" || j.status === "post_processing";
            return `
            <div class="job-card">
              <div class="job-top">
                <div>
                  <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
                    <strong>${escapeHtml(j.title)}</strong>
                    <span class="pill" style="background:${platformAccent(j.platform)}22;color:${platformAccent(j.platform)}">${escapeHtml(j.platformLabel)}</span>
                    <span class="pill ${statusClass}">${escapeHtml(j.phaseLabel)}</span>
                  </div>
                  <div class="job-url">
                    ${escapeHtml(j.uploader)} • ${escapeHtml(j.url)}
                  </div>
                </div>
                <div style="display:flex;gap:6px;flex-wrap:wrap;">
                  ${isActive ? `<button class="btn btn-sm" data-pause-job="${j.id}">${escapeHtml(tr("queue.pause"))}</button>` : ""}
                  ${isActive ? `<button class="btn btn-danger btn-sm" data-cancel-job="${j.id}">${escapeHtml(tr("queue.cancel"))}</button>` : ""}
                  ${j.status === "paused" ? `<button class="btn btn-primary btn-sm" data-resume-job="${j.id}">${escapeHtml(tr("queue.resume"))}</button>` : ""}
                  ${j.status === "failed" || j.status === "cancelled" ? `<button class="btn btn-sm" data-retry-job="${j.id}">${escapeHtml(tr("queue.retry"))}</button>` : ""}
                  ${j.finalFile ? `<button class="btn btn-primary btn-sm" data-open-file="${escapeHtml(j.finalFile)}">${escapeHtml(tr("queue.open"))}</button>` : ""}
                  ${j.finalFile ? `<button class="btn btn-sm" data-send-studio="${escapeHtml(j.finalFile)}">${escapeHtml(tr("queue.studio"))}</button>` : ""}
                  <button class="btn btn-sm" data-open-folder="${escapeHtml(j.finalFile ?? j.outputDir)}">${escapeHtml(tr("queue.folder"))}</button>
                  <button class="btn btn-sm" data-remove-job="${j.id}">${escapeHtml(tr("queue.remove"))}</button>
                </div>
              </div>
              <div class="progress-track">
                <div class="progress-fill ${fillClass}" style="width:${Math.min(100, Math.max(0, j.percent))}%"></div>
              </div>
              <div style="display:flex;justify-content:space-between;font-size:12px;color:var(--text-muted);flex-wrap:wrap;gap:6px;">
                <span>${j.percent.toFixed(1)}% ${j.downloaded ? `(${escapeHtml(j.downloaded)} / ${escapeHtml(j.total)})` : ""}</span>
                <span>${j.speed ? `${escapeHtml(tr("queue.speed"))} ${escapeHtml(j.speed)}` : ""} ${j.eta ? `• ETA: ${escapeHtml(j.eta)}` : ""}</span>
              </div>
              ${
                j.error
                  ? `<div class="error-box"><strong>${escapeHtml(j.error.title)}:</strong> ${escapeHtml(j.error.message)}<br/><small>${escapeHtml(tr("queue.tip"))} ${escapeHtml(j.error.suggestion)}</small></div>`
                  : ""
              }
            </div>`;
          })
          .join("")}
      </div>`;
}

function renderQueueTab(): string {
  const filters: { id: QueueFilter; label: string }[] = [
    { id: "all", label: tr("queue.filterAll") },
    { id: "active", label: tr("queue.filterActive") },
    { id: "paused", label: tr("queue.filterPaused") },
    { id: "completed", label: tr("queue.filterCompleted") },
    { id: "failed", label: tr("queue.filterFailed") },
  ];
  return `
    <div class="page-header">
      <div>
        <h2>${escapeHtml(tr("queue.title"))}</h2>
        <p>${escapeHtml(tr("queue.subtitle"))}</p>
      </div>
      <div style="display:flex;gap:6px;flex-wrap:wrap;">
        <button class="btn btn-sm" id="btn-pause-all">${escapeHtml(tr("queue.pauseAll"))}</button>
        <button class="btn btn-sm" id="btn-resume-all">${escapeHtml(tr("queue.resumeAll"))}</button>
        <button class="btn btn-sm" id="btn-retry-all">${escapeHtml(tr("queue.retryAll"))}</button>
        <button class="btn btn-sm" id="btn-clear-finished">${escapeHtml(tr("queue.clearDone"))}</button>
      </div>
    </div>
    <div class="chips">
      ${filters
        .map(
          (f) =>
            `<button class="btn btn-sm ${state.queueFilter === f.id ? "active-pill" : ""}" data-qfilter="${f.id}">${escapeHtml(f.label)}</button>`,
        )
        .join("")}
    </div>
    <div id="queue-cards-root">${renderQueueCardsMarkup()}</div>
  `;
}

function renderStudioTab(): string {
  return `
    <div class="page-header">
      <div>
        <h2>${escapeHtml(tr("studio.title"))}</h2>
        <p>${escapeHtml(tr("studio.subtitle"))}</p>
      </div>
    </div>

    <div class="card">
      <div class="card-title">${escapeHtml(tr("studio.cardTitle"))}</div>
      <div class="input-row">
        <input id="inp-tool-file" class="url-input" type="text" value="${escapeHtml(state.toolInputPath)}" placeholder="${escapeHtml(tr("studio.filePlaceholder"))}" />
        <button class="btn" id="btn-pick-media">${escapeHtml(tr("studio.pickFile"))}</button>
      </div>

      <div class="form-grid" style="margin-top:14px;">
        <div class="field">
          <label>${escapeHtml(tr("studio.operation"))}</label>
          <select id="sel-tool-op">
            <option value="compress_whatsapp" ${state.toolOperation === "compress_whatsapp" ? "selected" : ""}>${escapeHtml(tr("studio.opWhatsapp"))}</option>
            <option value="extract_audio" ${state.toolOperation === "extract_audio" ? "selected" : ""}>${escapeHtml(tr("studio.opExtractAudio"))}</option>
            <option value="trim_clip" ${state.toolOperation === "trim_clip" ? "selected" : ""}>${escapeHtml(tr("studio.opTrim"))}</option>
            <option value="convert_gif" ${state.toolOperation === "convert_gif" ? "selected" : ""}>${escapeHtml(tr("studio.opGif"))}</option>
            <option value="remux_mp4" ${state.toolOperation === "remux_mp4" ? "selected" : ""}>${escapeHtml(tr("studio.opRemux"))}</option>
          </select>
        </div>

        ${
          state.toolOperation === "extract_audio"
            ? `
          <div class="field">
            <label>${escapeHtml(tr("custom.audioFormat"))}</label>
            <select id="sel-tool-audio">
              <option value="mp3" ${state.toolAudioFormat === "mp3" ? "selected" : ""}>MP3</option>
              <option value="m4a" ${state.toolAudioFormat === "m4a" ? "selected" : ""}>M4A (AAC)</option>
              <option value="opus" ${state.toolAudioFormat === "opus" ? "selected" : ""}>OPUS</option>
              <option value="flac" ${state.toolAudioFormat === "flac" ? "selected" : ""}>FLAC</option>
              <option value="wav" ${state.toolAudioFormat === "wav" ? "selected" : ""}>WAV</option>
            </select>
          </div>`
            : ""
        }

        ${
          state.toolOperation === "trim_clip" || state.toolOperation === "convert_gif"
            ? `
          <div class="field">
            <label>${escapeHtml(tr("studio.startLabel"))}</label>
            <input id="inp-tool-start" type="text" value="${escapeHtml(state.toolStart)}" placeholder="00:05" />
          </div>
          <div class="field">
            <label>${escapeHtml(tr("studio.endLabel"))}</label>
            <input id="inp-tool-end" type="text" value="${escapeHtml(state.toolEnd)}" placeholder="00:20" />
          </div>`
            : ""
        }

        ${
          state.toolOperation === "convert_gif"
            ? `
          <div class="field">
            <label>${escapeHtml(tr("clip.gifDims"))}</label>
            <div style="display:flex;gap:6px;">
              <input id="inp-tool-fps" type="number" min="5" max="30" value="${state.toolGifFps}" style="width:76px;" />
              <input id="inp-tool-width" type="number" min="240" max="1280" value="${state.toolGifWidth}" style="flex:1;" />
            </div>
          </div>`
            : ""
        }
      </div>

      <div style="margin-top:14px;display:flex;justify-content:flex-end;">
        <button class="btn btn-primary" id="btn-run-tool" ${state.toolBusy ? "disabled" : ""}>
          ${escapeHtml(state.toolBusy ? tr("studio.processing") : tr("studio.run"))}
        </button>
      </div>
    </div>

    ${
      state.toolResult
        ? `
      <div class="card">
        <div class="card-title">
          <span>${escapeHtml(tr("studio.resultReady"))}</span>
          <span class="pill ok">${formatBytes(state.toolResult.outputSizeBytes)}</span>
        </div>
        <div style="font-size:13px;word-break:break-all;margin-bottom:10px;">${escapeHtml(state.toolResult.outputPath)}</div>
        <div style="display:flex;gap:8px;flex-wrap:wrap;">
          <button class="btn btn-primary btn-sm" data-open-file="${escapeHtml(state.toolResult.outputPath)}">${escapeHtml(tr("studio.openFile"))}</button>
          <button class="btn btn-sm" data-open-folder="${escapeHtml(state.toolResult.outputPath)}">${escapeHtml(tr("dl.openFolder"))}</button>
        </div>
      </div>`
        : ""
    }
  `;
}

function renderHistoryListMarkup(): string {
  const q = state.historySearch.trim().toLowerCase();
  const filtered = state.history.filter((h) => {
    const matchesPlatform = state.historyPlatform === "all" || h.platform === state.historyPlatform;
    const matchesSearch =
      !q ||
      h.title.toLowerCase().includes(q) ||
      h.uploader.toLowerCase().includes(q) ||
      h.url.toLowerCase().includes(q);
    return matchesPlatform && matchesSearch;
  });

  return filtered.length === 0
    ? `<div class="card empty-state">${escapeHtml(tr("history.empty"))}</div>`
    : `<div class="table-list">
        ${filtered
          .map(
            (h) => `
          <div class="job-card">
            <div class="job-top">
              <div>
                <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
                  <strong>${escapeHtml(h.title)}</strong>
                  <span class="pill" style="background:${platformAccent(h.platform)}22;color:${platformAccent(h.platform)}">${escapeHtml(h.platformLabel)}</span>
                  <span class="pill">${escapeHtml(h.preset)}</span>
                  ${h.isPlaylist ? `<span class="pill warn">Playlist</span>` : ""}
                </div>
                <div class="job-url">
                  ${escapeHtml(h.uploader)} • ${formatDateShort(h.createdAt)} • ${formatBytes(h.fileSizeBytes)}
                </div>
              </div>
              <div style="display:flex;gap:6px;flex-wrap:wrap;">
                ${h.filePath ? `<button class="btn btn-primary btn-sm" data-open-file="${escapeHtml(h.filePath)}">${escapeHtml(tr("queue.open"))}</button>` : ""}
                ${h.filePath ? `<button class="btn btn-sm" data-send-studio="${escapeHtml(h.filePath)}">${escapeHtml(tr("queue.studio"))}</button>` : ""}
                <button class="btn btn-sm" data-open-folder="${escapeHtml(h.filePath ?? h.outputDir)}">${escapeHtml(tr("queue.folder"))}</button>
                <button class="btn btn-sm" data-redownload="${escapeHtml(h.url)}">${escapeHtml(h.isPlaylist ? tr("history.sync") : tr("history.redownload"))}</button>
                <button class="btn btn-sm" data-del-hist="${h.id}">${escapeHtml(tr("history.delete"))}</button>
              </div>
            </div>
          </div>`,
          )
          .join("")}
      </div>`;
}

function renderHistoryTab(): string {
  const stats = computeHistoryStats(state.history);
  return `
    <div class="page-header">
      <div>
        <h2>${escapeHtml(tr("history.title"))}</h2>
        <p>${escapeHtml(tr("history.subtitle"))}</p>
      </div>
      <button class="btn btn-danger btn-sm" id="btn-clear-history">${escapeHtml(tr("history.clear"))}</button>
    </div>

    <div class="stats-grid">
      <div class="stat-card"><small>${escapeHtml(tr("history.statTotal"))}</small><strong>${stats.totalCount}</strong></div>
      <div class="stat-card"><small>${escapeHtml(tr("history.statVolume"))}</small><strong>${formatBytes(stats.totalBytes)}</strong></div>
      <div class="stat-card"><small>${escapeHtml(tr("history.statTop"))}</small><strong>${escapeHtml(stats.topPlatform)}</strong></div>
    </div>

    <div class="card">
      <div class="input-row">
        <input id="inp-hist-search" class="url-input" type="text" value="${escapeHtml(state.historySearch)}" placeholder="${escapeHtml(tr("history.searchPlaceholder"))}" />
        <select id="sel-hist-platform">
          <option value="all" ${state.historyPlatform === "all" ? "selected" : ""}>${escapeHtml(tr("history.allPlatforms"))}</option>
          <option value="youtube" ${state.historyPlatform === "youtube" ? "selected" : ""}>YouTube</option>
          <option value="instagram" ${state.historyPlatform === "instagram" ? "selected" : ""}>Instagram</option>
          <option value="tiktok" ${state.historyPlatform === "tiktok" ? "selected" : ""}>TikTok</option>
          <option value="twitter_x" ${state.historyPlatform === "twitter_x" ? "selected" : ""}>X / Twitter</option>
          <option value="twitch" ${state.historyPlatform === "twitch" ? "selected" : ""}>Twitch</option>
          <option value="soundcloud" ${state.historyPlatform === "soundcloud" ? "selected" : ""}>SoundCloud</option>
        </select>
      </div>
    </div>

    <div id="history-list-root">${renderHistoryListMarkup()}</div>
  `;
}

function renderCleanupTab(): string {
  const dir = state.cleanupDir || state.config?.outputDir || "";
  const scan = state.cleanupScan;
  const selectedBytes = scan
    ? scan.files
        .filter((f) => state.cleanupSelected.has(f.path))
        .reduce((acc, f) => acc + f.sizeBytes, 0)
    : 0;

  return `
    <div class="page-header">
      <div>
        <h2>${escapeHtml(tr("cleanup.title"))}</h2>
        <p>${escapeHtml(tr("cleanup.subtitle"))}</p>
      </div>
    </div>

    <div class="card">
      <div class="form-grid">
        <div class="field field-wide">
          <label>${escapeHtml(tr("cleanup.targetDir"))}</label>
          <div class="input-row">
            <input id="inp-clean-dir" class="url-input" type="text" value="${escapeHtml(dir)}" />
            <button class="btn" id="btn-clean-pick">${escapeHtml(tr("cleanup.pickFolder"))}</button>
          </div>
        </div>
        <div class="field">
          <label>${escapeHtml(tr("cleanup.category"))}</label>
          <select id="sel-clean-cat">
            <option value="temporaries" ${state.cleanupCategory === "temporaries" ? "selected" : ""}>${escapeHtml(tr("cleanup.catTemp"))}</option>
            <option value="videos" ${state.cleanupCategory === "videos" ? "selected" : ""}>${escapeHtml(tr("cleanup.catVideos"))}</option>
            <option value="audios" ${state.cleanupCategory === "audios" ? "selected" : ""}>${escapeHtml(tr("cleanup.catAudios"))}</option>
            <option value="all" ${state.cleanupCategory === "all" ? "selected" : ""}>${escapeHtml(tr("cleanup.catAll"))}</option>
          </select>
        </div>
      </div>

      <div style="margin-top:12px;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px;">
        <label style="display:flex;align-items:center;gap:8px;font-size:13px;">
          <input id="chk-clean-trash" type="checkbox" ${state.cleanupUseTrash ? "checked" : ""} />
          ${escapeHtml(tr("cleanup.useTrash"))}
        </label>
        <button class="btn btn-primary" id="btn-clean-scan">${escapeHtml(tr("cleanup.scan"))}</button>
      </div>
    </div>

    ${
      scan
        ? `
      <div class="card">
        <div class="card-title">
          <span>${escapeHtml(tr("cleanup.foundSummary", { total: scan.files.length, selected: state.cleanupSelected.size, size: formatBytes(selectedBytes) }))}</span>
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            <button class="btn btn-sm" id="btn-clean-all">${escapeHtml(tr("cleanup.selectAll"))}</button>
            <button class="btn btn-sm" id="btn-clean-none">${escapeHtml(tr("cleanup.selectNone"))}</button>
            <button class="btn btn-danger btn-sm" id="btn-clean-ask" ${state.cleanupSelected.size === 0 ? "disabled" : ""}>
              ${escapeHtml(state.cleanupUseTrash ? tr("cleanup.moveTrash") : tr("cleanup.deletePerm"))}
            </button>
          </div>
        </div>
        ${
          state.cleanupConfirmOpen
            ? `
            <div class="error-box" style="margin-bottom:12px;display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;">
              <span>${escapeHtml(tr("cleanup.confirmText", { count: state.cleanupSelected.size, size: formatBytes(selectedBytes), mode: state.cleanupUseTrash ? tr("cleanup.modeTrash") : tr("cleanup.modePerm") }))}</span>
              <div style="display:flex;gap:6px;">
                <button class="btn btn-danger btn-sm" id="btn-clean-confirm">${escapeHtml(tr("cleanup.confirmNow"))}</button>
                <button class="btn btn-sm" id="btn-clean-cancel">${escapeHtml(tr("queue.cancel"))}</button>
              </div>
            </div>`
            : ""
        }
        ${
          scan.files.length === 0
            ? `<div class="empty-state">${escapeHtml(tr("cleanup.empty"))}</div>`
            : `<div class="table-list">
                ${scan.files
                  .map(
                    (f) => `
                  <label class="file-row" style="cursor:pointer;">
                    <span style="display:flex;align-items:center;gap:8px;">
                      <input type="checkbox" data-clean-file="${escapeHtml(f.path)}" ${state.cleanupSelected.has(f.path) ? "checked" : ""} />
                      <span>${escapeHtml(f.name)}</span>
                    </span>
                    <span style="color:var(--text-muted)">${formatBytes(f.sizeBytes)}</span>
                  </label>`,
                  )
                  .join("")}
              </div>`
        }
      </div>`
        : ""
    }
  `;
}

function renderDoctorTab(): string {
  const d = state.doctor;
  const tools = d ? [d.ytdlp, d.ffmpeg, d.ffprobe, d.jsRuntime] : [];

  return `
    <div class="page-header">
      <div>
        <h2>${escapeHtml(tr("doctor.title"))}</h2>
        <p>${escapeHtml(tr("doctor.subtitle"))}</p>
      </div>
      <div style="display:flex;gap:8px;flex-wrap:wrap;">
        <button class="btn" id="btn-doc-refresh" ${state.doctorBusy ? "disabled" : ""}>${escapeHtml(tr("doctor.refresh"))}</button>
        <button class="btn btn-primary" id="btn-doc-ytdlp" ${state.doctorBusy ? "disabled" : ""}>${escapeHtml(tr("doctor.installYtdlp"))}</button>
        <button class="btn" id="btn-doc-ffmpeg" ${state.doctorBusy ? "disabled" : ""}>${escapeHtml(tr("doctor.installFfmpeg"))}</button>
      </div>
    </div>

    ${state.doctorBusy ? `<div class="banner">${escapeHtml(state.doctorBusy)}</div>` : ""}

    ${
      d
        ? `
      <div class="doctor-grid">
        ${tools
          .map(
            (tool) => `
          <div class="card">
            <div class="card-title">
              <span>${escapeHtml(tool.name)}</span>
              <span class="pill ${tool.found ? "ok" : "err"}">${tool.found ? "OK" : escapeHtml(tr("doctor.missing"))}</span>
            </div>
            <div style="font-size:12.5px;margin-bottom:6px;"><strong>${escapeHtml(tr("doctor.version"))}</strong> ${escapeHtml(tool.version ?? "—")}</div>
            <div style="font-size:11.5px;color:var(--text-muted);word-break:break-all;margin-bottom:6px;">${escapeHtml(tool.path ?? tr("doctor.notFound"))}</div>
            <div style="font-size:12px;color:var(--text-muted);">${escapeHtml(tool.note)}</div>
          </div>`,
          )
          .join("")}
        <div class="card">
          <div class="card-title">
            <span>${escapeHtml(tr("doctor.folderCard"))}</span>
            <span class="pill ${d.outputDirWritable ? "ok" : "err"}">${escapeHtml(d.outputDirWritable ? tr("doctor.writable") : tr("doctor.noWrite"))}</span>
          </div>
          <div style="font-size:12px;word-break:break-all;margin-bottom:6px;">${escapeHtml(d.outputDir)}</div>
          <div style="font-size:12.5px;"><strong>${escapeHtml(tr("doctor.freeSpace"))}</strong> ${formatBytes(d.freeDiskBytes)}</div>
          <div style="font-size:12px;color:var(--text-muted);margin-top:4px;">${escapeHtml(tr("doctor.system"))} ${escapeHtml(d.osLabel)}</div>
        </div>
      </div>`
        : `<div class="card empty-state">${escapeHtml(tr("doctor.loading"))}</div>`
    }
  `;
}

function renderSettingsTab(): string {
  const cfg = state.config!;
  return `
    <div class="page-header">
      <div>
        <h2>${escapeHtml(tr("settings.title"))}</h2>
        <p>${escapeHtml(tr("settings.subtitle"))}</p>
      </div>
      <div style="display:flex;gap:8px;flex-wrap:wrap;">
        <button class="btn btn-sm" id="btn-export-backup">${escapeHtml(tr("settings.export"))}</button>
        <button class="btn btn-sm" id="btn-import-backup">${escapeHtml(tr("settings.import"))}</button>
        <button class="btn btn-sm" id="btn-clear-archive">${escapeHtml(tr("settings.clearArchive"))}</button>
        <button class="btn btn-primary" id="btn-save-settings">${escapeHtml(tr("settings.save"))}</button>
      </div>
    </div>

    <div class="card">
      <div class="card-title">${escapeHtml(tr("settings.secMedia"))}</div>
      <div class="form-grid">
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.sponsor"))}</strong><small>${escapeHtml(tr("settings.sponsorHint"))}</small></div>
          <input id="cfg-sponsor" type="checkbox" ${cfg.sponsorBlock ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.subs"))}</strong><small>${escapeHtml(tr("settings.subsHint"))}</small></div>
          <input id="cfg-subs" type="checkbox" ${cfg.subtitles ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.autoSubs"))}</strong><small>${escapeHtml(tr("settings.autoSubsHint"))}</small></div>
          <input id="cfg-autosubs" type="checkbox" ${cfg.autoSubtitles ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.srt"))}</strong><small>${escapeHtml(tr("settings.srtHint"))}</small></div>
          <input id="cfg-srt" type="checkbox" ${cfg.keepExternalSrt ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.meta"))}</strong><small>${escapeHtml(tr("settings.metaHint"))}</small></div>
          <input id="cfg-meta" type="checkbox" ${cfg.embedMetadata ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.archive"))}</strong><small>${escapeHtml(tr("settings.archiveHint"))}</small></div>
          <input id="cfg-archive" type="checkbox" ${cfg.useDownloadArchive ? "checked" : ""} />
        </div>
      </div>

      <div style="margin-top:12px;">
        <label style="font-size:12px;font-weight:600;color:var(--text-muted);display:block;margin-bottom:6px;">${escapeHtml(tr("settings.sponsorCats"))}</label>
        <div class="chips">
          ${ALL_SPONSOR_CAT_IDS.map(
            (cat) => `
            <label class="chip" style="display:inline-flex;align-items:center;gap:5px;">
              <input type="checkbox" data-sponsor-cat="${cat}" ${cfg.sponsorBlockCategories.includes(cat) ? "checked" : ""} />
              <span>${escapeHtml(tr(`sponsor.${cat}` as I18nKey))}</span>
            </label>`,
          ).join("")}
        </div>
      </div>
    </div>

    <div class="card">
      <div class="card-title">${escapeHtml(tr("settings.secPaths"))}</div>
      <div class="form-grid">
        <div class="field">
          <label>${escapeHtml(tr("settings.language"))}</label>
          <select id="cfg-language">
            <option value="en" ${cfg.language === "en" ? "selected" : ""}>English (Default)</option>
            <option value="pt-BR" ${cfg.language === "pt-BR" ? "selected" : ""}>Portugues (Brasil)</option>
          </select>
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.tpl"))}</label>
          <select id="cfg-tpl">
            <option value="uploader_title" ${cfg.filenameTemplate === "uploader_title" ? "selected" : ""}>${escapeHtml(tr("settings.tplUploaderTitle"))}</option>
            <option value="title_uploader" ${cfg.filenameTemplate === "title_uploader" ? "selected" : ""}>${escapeHtml(tr("settings.tplTitleUploader"))}</option>
            <option value="date_uploader_title" ${cfg.filenameTemplate === "date_uploader_title" ? "selected" : ""}>${escapeHtml(tr("settings.tplDateUploaderTitle"))}</option>
            <option value="title_only" ${cfg.filenameTemplate === "title_only" ? "selected" : ""}>${escapeHtml(tr("settings.tplTitleOnly"))}</option>
            <option value="custom" ${cfg.filenameTemplate === "custom" ? "selected" : ""}>${escapeHtml(tr("settings.tplCustom"))}</option>
          </select>
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.tplCustomLabel"))}</label>
          <input id="cfg-tpl-custom" type="text" value="${escapeHtml(cfg.customFilenameTemplate)}" placeholder="%(title)s [%(id)s].%(ext)s" />
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.folderOrg"))}</label>
          <select id="cfg-folder-org">
            <option value="flat" ${cfg.folderOrganization === "flat" ? "selected" : ""}>${escapeHtml(tr("settings.orgFlat"))}</option>
            <option value="by_platform" ${cfg.folderOrganization === "by_platform" ? "selected" : ""}>${escapeHtml(tr("settings.orgPlatform"))}</option>
            <option value="by_channel" ${cfg.folderOrganization === "by_channel" ? "selected" : ""}>${escapeHtml(tr("settings.orgChannel"))}</option>
          </select>
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.subLangs"))}</label>
          <input id="cfg-sub-langs" type="text" value="${escapeHtml(cfg.subtitleLangs)}" placeholder="pt,en.*" />
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.rateLimit"))}</label>
          <input id="cfg-rate-limit" type="text" value="${escapeHtml(cfg.rateLimit)}" placeholder="${escapeHtml(tr("settings.unlimited"))}" />
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.proxy"))}</label>
          <input id="cfg-proxy" type="text" value="${escapeHtml(cfg.proxyUrl)}" placeholder="http://127.0.0.1:8080 or socks5://..." />
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.cookies"))}</label>
          <select id="cfg-cookies">
            ${(["none", "chrome", "edge", "firefox", "brave", "opera", "vivaldi"] as CookiesBrowser[])
              .map(
                (b) =>
                  `<option value="${b}" ${cfg.cookiesBrowser === b ? "selected" : ""}>${b === "none" ? escapeHtml(tr("settings.disabled")) : b.toUpperCase()}</option>`,
              )
              .join("")}
          </select>
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.plPolicy"))}</label>
          <select id="cfg-pl-mode">
            <option value="ask" ${cfg.playlistMode === "ask" ? "selected" : ""}>${escapeHtml(tr("settings.plAsk"))}</option>
            <option value="single_only" ${cfg.playlistMode === "single_only" ? "selected" : ""}>${escapeHtml(tr("settings.plSingle"))}</option>
            <option value="full_playlist" ${cfg.playlistMode === "full_playlist" ? "selected" : ""}>${escapeHtml(tr("settings.plFull"))}</option>
          </select>
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.concurrent"))}</label>
          <input id="cfg-concurrent" type="number" min="1" max="5" value="${cfg.maxConcurrentDownloads}" />
        </div>
        <div class="field">
          <label>${escapeHtml(tr("settings.themeLabel"))}</label>
          <select id="cfg-theme">
            <option value="dark" ${cfg.theme === "dark" ? "selected" : ""}>${escapeHtml(tr("theme.dark"))}</option>
            <option value="midnight" ${cfg.theme === "midnight" ? "selected" : ""}>${escapeHtml(tr("theme.midnight"))}</option>
            <option value="light" ${cfg.theme === "light" ? "selected" : ""}>${escapeHtml(tr("theme.light"))}</option>
          </select>
        </div>
      </div>
    </div>

    <div class="card">
      <div class="card-title">${escapeHtml(tr("settings.secDesktop"))}</div>
      <div class="form-grid">
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.radar"))}</strong><small>${escapeHtml(tr("settings.radarHint"))}</small></div>
          <input id="cfg-radar" type="checkbox" ${cfg.clipboardRadar ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.radarAuto"))}</strong><small>${escapeHtml(tr("settings.radarAutoHint"))}</small></div>
          <input id="cfg-radar-auto" type="checkbox" ${cfg.radarAutoQueue ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.tray"))}</strong><small>${escapeHtml(tr("settings.trayHint"))}</small></div>
          <input id="cfg-tray" type="checkbox" ${cfg.closeToTray ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.openDone"))}</strong><small>${escapeHtml(tr("settings.openDoneHint"))}</small></div>
          <input id="cfg-open-done" type="checkbox" ${cfg.openFolderOnComplete ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.sound"))}</strong><small>${escapeHtml(tr("settings.soundHint"))}</small></div>
          <input id="cfg-sound" type="checkbox" ${cfg.soundOnComplete ? "checked" : ""} />
        </div>
        <div class="toggle-row">
          <div><strong>${escapeHtml(tr("settings.restrict"))}</strong><small>${escapeHtml(tr("settings.restrictHint"))}</small></div>
          <input id="cfg-restrict" type="checkbox" ${cfg.restrictFilenames ? "checked" : ""} />
        </div>
      </div>
    </div>
  `;
}

function logMatchesFilter(ev: LogEvent): boolean {
  if (state.logFilter === "cmd" && ev.level !== "cmd" && ev.level !== "info") return false;
  if (state.logFilter === "error" && ev.level !== "stderr" && ev.level !== "error" && ev.level !== "warn") return false;
  const q = state.logSearch.trim().toLowerCase();
  if (q && !ev.text.toLowerCase().includes(q)) return false;
  return true;
}

function renderLogLinesMarkup(): string {
  const filtered = state.logs.filter(logMatchesFilter).slice(-250);
  if (filtered.length === 0) {
    return `<div style="color:#64748b">${escapeHtml(tr("log.empty"))}</div>`;
  }
  return filtered
    .map((l) => `<div class="log-line-${escapeHtml(l.level)}">[${escapeHtml(l.timestamp)}] ${escapeHtml(l.text)}</div>`)
    .join("");
}

function renderModalsMarkup(): string {
  if (state.commandXrayText !== null) {
    return `
      <div class="modal-backdrop" id="modal-backdrop">
        <div class="modal-card">
          <div class="card-title" style="margin:0;">
            <span>${escapeHtml(tr("modal.xrayTitle"))}</span>
            <button class="btn btn-sm" id="btn-close-modal">${escapeHtml(tr("modal.close"))}</button>
          </div>
          <p style="margin:0;font-size:12.5px;color:var(--text-muted);">${escapeHtml(tr("modal.xrayDesc"))}</p>
          <div class="code-box">${escapeHtml(state.commandXrayText)}</div>
          <div style="display:flex;justify-content:flex-end;gap:8px;">
            <button class="btn btn-primary btn-sm" id="btn-copy-xray">${escapeHtml(tr("modal.copyCmd"))}</button>
          </div>
        </div>
      </div>`;
  }
  if (state.showShortcutsModal) {
    return `
      <div class="modal-backdrop" id="modal-backdrop">
        <div class="modal-card">
          <div class="card-title" style="margin:0;">
            <span>${escapeHtml(tr("modal.shortcutsTitle"))}</span>
            <button class="btn btn-sm" id="btn-close-modal">${escapeHtml(tr("modal.close"))}</button>
          </div>
          <div class="table-list">
            <div class="file-row"><span>${escapeHtml(tr("modal.scNav"))}</span><span class="kbd">Ctrl + 1 .. 7</span></div>
            <div class="file-row"><span>${escapeHtml(tr("modal.scUrl"))}</span><span class="kbd">Ctrl + K</span></div>
            <div class="file-row"><span>${escapeHtml(tr("modal.scLog"))}</span><span class="kbd">Ctrl + L</span></div>
            <div class="file-row"><span>${escapeHtml(tr("modal.scHelp"))}</span><span class="kbd">Shift + ?</span></div>
            <div class="file-row"><span>${escapeHtml(tr("modal.scEsc"))}</span><span class="kbd">Esc</span></div>
          </div>
        </div>
      </div>`;
  }
  return "";
}

function render() {
  const root = document.getElementById("app");
  if (!root || !state.config) return;

  const lang = currentLang();
  const prevScroll = document.querySelector<HTMLElement>(".main-scroll")?.scrollTop ?? 0;
  const activeCount = state.jobs.filter(
    (j) => j.status === "queued" || j.status === "downloading" || j.status === "post_processing",
  ).length;

  let bodyHtml = "";
  switch (state.tab) {
    case "download":
      bodyHtml = renderDownloadTab();
      break;
    case "queue":
      bodyHtml = renderQueueTab();
      break;
    case "studio":
      bodyHtml = renderStudioTab();
      break;
    case "history":
      bodyHtml = renderHistoryTab();
      break;
    case "cleanup":
      bodyHtml = renderCleanupTab();
      break;
    case "doctor":
      bodyHtml = renderDoctorTab();
      break;
    case "settings":
      bodyHtml = renderSettingsTab();
      break;
  }

  const navItems: { id: TabId; label: string }[] = [
    { id: "download", label: tr("nav.download") },
    { id: "queue", label: tr("nav.queue") },
    { id: "studio", label: tr("nav.studio") },
    { id: "history", label: tr("nav.history") },
    { id: "cleanup", label: tr("nav.cleanup") },
    { id: "doctor", label: tr("nav.doctor") },
    { id: "settings", label: tr("nav.settings") },
  ];

  root.innerHTML = `
    <div class="shell">
      <aside class="sidebar">
        <div class="brand">
          <div class="brand-mark">P</div>
          <div>
            <h1>PulseDL</h1>
            <span>Studio v2.1.1</span>
          </div>
        </div>

        <nav class="nav">
          ${navItems
            .map(
              (item) => `
            <button class="nav-btn ${state.tab === item.id ? "active" : ""}" data-tab="${item.id}">
              <span class="nav-btn-left">${ICONS[item.id]}<span>${escapeHtml(item.label)}</span></span>
              ${item.id === "queue" ? `<span id="nav-queue-badge">${activeCount > 0 ? `<span class="nav-badge">${activeCount}</span>` : ""}</span>` : ""}
            </button>`,
            )
            .join("")}
        </nav>

        <div class="sidebar-footer">
          <div class="sidebar-health" id="sidebar-health-slot">${renderSidebarHealthMarkup()}</div>
          <div class="radar-pill">
            <span><i class="dot ${state.config.clipboardRadar ? "on" : "off"}"></i>${escapeHtml(tr("sidebar.radar"))}</span>
            <button class="btn btn-sm" id="btn-quick-radar">${state.config.clipboardRadar ? "ON" : "OFF"}</button>
          </div>
          <div style="display:flex;gap:6px;">
            <button class="btn btn-sm" id="btn-quick-theme" style="flex:1;">${escapeHtml(tr("sidebar.theme"))}: ${escapeHtml(themeDisplayName(lang, state.config.theme))}</button>
            <button class="btn btn-sm" id="btn-quick-lang" title="${escapeHtml(tr("sidebar.langTitle"))}">${lang === "pt-BR" ? "PT" : "EN"}</button>
            <button class="btn btn-sm" id="btn-open-shortcuts" title="${escapeHtml(tr("sidebar.shortcutsTitle"))}">?</button>
          </div>
        </div>
      </aside>

      <main class="workspace">
        <div class="drop-overlay" id="drop-overlay">${escapeHtml(tr("drop.overlay"))}</div>
        <div class="main-scroll">${bodyHtml}</div>

        <section class="log-drawer ${state.logExpanded ? "expanded" : "collapsed"}">
          <div class="log-header" id="log-header">
            <span><strong>${escapeHtml(tr("log.title"))}</strong> — <span id="log-count">${state.logs.length}</span> ${escapeHtml(tr("log.lines"))}</span>
            <div class="log-controls">
              <select id="sel-log-filter" style="padding:2px 6px;font-size:11px;height:24px;">
                <option value="all" ${state.logFilter === "all" ? "selected" : ""}>${escapeHtml(tr("log.all"))}</option>
                <option value="cmd" ${state.logFilter === "cmd" ? "selected" : ""}>${escapeHtml(tr("log.cmds"))}</option>
                <option value="error" ${state.logFilter === "error" ? "selected" : ""}>${escapeHtml(tr("log.errors"))}</option>
              </select>
              <input id="inp-log-search" type="text" value="${escapeHtml(state.logSearch)}" placeholder="${escapeHtml(tr("log.filterPlaceholder"))}" style="padding:2px 7px;font-size:11px;height:24px;width:120px;" />
              <button class="btn btn-sm" id="btn-copy-log" style="padding:2px 8px;font-size:11px;">${escapeHtml(tr("log.copy"))}</button>
              <button class="btn btn-sm" id="btn-clear-log" style="padding:2px 8px;font-size:11px;">${escapeHtml(tr("preview.clear"))}</button>
              <span>${state.logExpanded ? "▼" : "▲ Ctrl+L"}</span>
            </div>
          </div>
          <div class="log-body" id="log-body">${renderLogLinesMarkup()}</div>
        </section>
      </main>
    </div>
    ${renderModalsMarkup()}
    <div id="toast-slot">${state.toast ? `<div class="toast">${escapeHtml(state.toast)}</div>` : ""}</div>
  `;

  bindEvents();
  const mainScroll = document.querySelector<HTMLElement>(".main-scroll");
  if (mainScroll) mainScroll.scrollTop = prevScroll;
  const logBody = document.getElementById("log-body");
  if (logBody && state.logExpanded) {
    logBody.scrollTop = logBody.scrollHeight;
  }
}

function appendLogToDom(ev: LogEvent) {
  const countEl = document.getElementById("log-count");
  if (countEl) countEl.textContent = String(state.logs.length);
  if (!logMatchesFilter(ev)) return;
  const body = document.getElementById("log-body");
  if (!body) return;
  if (body.childElementCount === 1 && !body.firstElementChild?.className) body.innerHTML = "";
  const line = document.createElement("div");
  line.className = `log-line-${ev.level}`;
  line.textContent = `[${ev.timestamp}] ${ev.text}`;
  body.appendChild(line);
  while (body.childElementCount > 250) {
    body.firstElementChild?.remove();
  }
  if (state.logExpanded) {
    body.scrollTop = body.scrollHeight;
  }
}

function bindCommonFileButtons(scope: ParentNode) {
  scope.querySelectorAll<HTMLButtonElement>("[data-open-file]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      try {
        await api.openPathInOs(btn.dataset.openFile!);
      } catch (err) {
        showToast(String(err));
      }
    });
  });
  scope.querySelectorAll<HTMLButtonElement>("[data-open-folder]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      try {
        await api.revealInFolder(btn.dataset.openFolder!);
      } catch (err) {
        showToast(String(err));
      }
    });
  });
  scope.querySelectorAll<HTMLButtonElement>("[data-send-studio]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.toolInputPath = btn.dataset.sendStudio!;
      state.toolResult = null;
      state.tab = "studio";
      render();
    });
  });
}

function bindQueueItemButtons(scope: ParentNode) {
  bindCommonFileButtons(scope);
  scope.querySelectorAll<HTMLButtonElement>("[data-pause-job]").forEach((btn) => {
    btn.addEventListener("click", () => void api.pauseJob(btn.dataset.pauseJob!));
  });
  scope.querySelectorAll<HTMLButtonElement>("[data-resume-job]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      try {
        await api.resumeJob(btn.dataset.resumeJob!);
      } catch (err) {
        showToast(String(err));
      }
    });
  });
  scope.querySelectorAll<HTMLButtonElement>("[data-cancel-job]").forEach((btn) => {
    btn.addEventListener("click", () => void api.cancelJob(btn.dataset.cancelJob!));
  });
  scope.querySelectorAll<HTMLButtonElement>("[data-retry-job]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      try {
        await api.retryJob(btn.dataset.retryJob!);
      } catch (err) {
        showToast(String(err));
      }
    });
  });
  scope.querySelectorAll<HTMLButtonElement>("[data-remove-job]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      state.jobs = await api.removeJob(btn.dataset.removeJob!);
      patchQueueInDom();
    });
  });
}

function patchQueueInDom() {
  const activeCount = state.jobs.filter(
    (j) => j.status === "queued" || j.status === "downloading" || j.status === "post_processing",
  ).length;
  const badge = document.getElementById("nav-queue-badge");
  if (badge) {
    badge.innerHTML = activeCount > 0 ? `<span class="nav-badge">${activeCount}</span>` : "";
  }
  if (state.tab === "queue") {
    const root = document.getElementById("queue-cards-root");
    if (root) {
      root.innerHTML = renderQueueCardsMarkup();
      bindQueueItemButtons(root);
    }
  }
}

function bindHistoryItemButtons(scope: ParentNode) {
  bindCommonFileButtons(scope);
  scope.querySelectorAll<HTMLButtonElement>("[data-del-hist]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      state.history = await api.deleteHistoryItem(btn.dataset.delHist!);
      patchHistoryListInDom();
    });
  });
  scope.querySelectorAll<HTMLButtonElement>("[data-redownload]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.tab = "download";
      void handleUrlChanged(btn.dataset.redownload!);
    });
  });
}

function patchHistoryListInDom() {
  const root = document.getElementById("history-list-root");
  if (!root) return;
  root.innerHTML = renderHistoryListMarkup();
  bindHistoryItemButtons(root);
}

function bindEvents() {
  document.querySelectorAll<HTMLButtonElement>("[data-tab]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.dataset.tab as TabId;
      state.tab = target;
      if (target === "doctor" && !state.doctor) {
        void refreshDoctor();
      } else {
        render();
      }
    });
  });

  document.getElementById("btn-quick-radar")?.addEventListener("click", async () => {
    if (!state.config) return;
    state.config = await api.saveConfig({
      ...state.config,
      clipboardRadar: !state.config.clipboardRadar,
    });
    render();
  });

  document.getElementById("btn-quick-theme")?.addEventListener("click", async () => {
    if (!state.config) return;
    const next = cycleTheme(state.config.theme);
    state.config = await api.saveConfig({ ...state.config, theme: next });
    applyTheme(next);
    render();
  });

  document.getElementById("btn-quick-lang")?.addEventListener("click", async () => {
    if (!state.config) return;
    const next: LanguageCode = state.config.language === "pt-BR" ? "en" : "pt-BR";
    state.config = await api.saveConfig({ ...state.config, language: next });
    applyLanguage(next);
    render();
  });

  document.getElementById("btn-open-shortcuts")?.addEventListener("click", () => {
    state.showShortcutsModal = true;
    render();
  });

  document.getElementById("btn-close-modal")?.addEventListener("click", () => {
    state.showShortcutsModal = false;
    state.commandXrayText = null;
    render();
  });
  document.getElementById("modal-backdrop")?.addEventListener("click", (e) => {
    if (e.target === e.currentTarget) {
      state.showShortcutsModal = false;
      state.commandXrayText = null;
      render();
    }
  });
  document.getElementById("btn-copy-xray")?.addEventListener("click", async () => {
    if (!state.commandXrayText) return;
    try {
      await api.copyToClipboard(state.commandXrayText);
    } catch {
      await navigator.clipboard?.writeText(state.commandXrayText);
    }
    showToast(tr("toast.cmdCopied"));
  });

  document.getElementById("log-header")?.addEventListener("click", (e) => {
    const tag = (e.target as HTMLElement).tagName;
    if (tag === "BUTTON" || tag === "SELECT" || tag === "INPUT") return;
    state.logExpanded = !state.logExpanded;
    render();
  });
  (document.getElementById("sel-log-filter") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.logFilter = (e.target as HTMLSelectElement).value as LogFilter;
    const body = document.getElementById("log-body");
    if (body) body.innerHTML = renderLogLinesMarkup();
  });
  (document.getElementById("inp-log-search") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.logSearch = (e.target as HTMLInputElement).value;
    const body = document.getElementById("log-body");
    if (body) body.innerHTML = renderLogLinesMarkup();
  });
  document.getElementById("btn-clear-log")?.addEventListener("click", () => {
    state.logs = [];
    const body = document.getElementById("log-body");
    if (body) body.innerHTML = renderLogLinesMarkup();
    const c = document.getElementById("log-count");
    if (c) c.textContent = "0";
  });
  document.getElementById("btn-copy-log")?.addEventListener("click", async () => {
    const text = state.logs.filter(logMatchesFilter).map((l) => `[${l.timestamp}] ${l.text}`).join("\n");
    try {
      await api.copyToClipboard(text);
    } catch {
      await navigator.clipboard?.writeText(text);
    }
    showToast(tr("toast.logCopied"));
  });

  const urlInput = document.getElementById("url-input") as HTMLInputElement | null;
  let urlAnalyzeTimer: number | null = null;
  urlInput?.addEventListener("input", () => {
    const val = urlInput.value;
    state.urlInput = val;
    if (urlAnalyzeTimer !== null) window.clearTimeout(urlAnalyzeTimer);
    urlAnalyzeTimer = window.setTimeout(async () => {
      const prevPl = Boolean(state.analyzedUrl?.isPlaylist);
      try {
        state.analyzedUrl = val.trim() ? await api.analyzeUrl(val) : null;
      } catch {
        state.analyzedUrl = null;
      }
      const nextPl = Boolean(state.analyzedUrl?.isPlaylist);
      if (prevPl !== nextPl) {
        if (nextPl && state.config) {
          state.playlistMode =
            state.config.playlistMode === "full_playlist" ? "full_playlist" : "single_only";
        } else {
          state.playlistMode = "single_only";
        }
        render();
      } else {
        const badgeSlot = document.getElementById("analyzed-badge-slot");
        if (badgeSlot) {
          badgeSlot.innerHTML = state.analyzedUrl
            ? `<span class="pill" style="background:${platformAccent(state.analyzedUrl.platform)}22;color:${platformAccent(state.analyzedUrl.platform)}">${escapeHtml(state.analyzedUrl.platformLabel)}${state.analyzedUrl.isPlaylist ? " • Playlist" : ""}</span>`
            : "";
        }
      }
    }, 320);
  });
  urlInput?.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      state.urlInput = urlInput.value;
      void handleStartDownload(false);
    }
  });
  const batchArea = document.getElementById("batch-textarea") as HTMLTextAreaElement | null;
  batchArea?.addEventListener("input", () => {
    state.batchInput = batchArea.value;
  });

  document.getElementById("btn-xray")?.addEventListener("click", () => void handleShowCommandXray());
  document.getElementById("btn-probe")?.addEventListener("click", () => {
    if (urlInput) state.urlInput = urlInput.value;
    void handleProbe();
  });
  document.getElementById("btn-start-dl")?.addEventListener("click", () => {
    if (urlInput) state.urlInput = urlInput.value;
    void handleStartDownload(false);
  });
  document.getElementById("btn-dl-thumb")?.addEventListener("click", () => void handleStartDownload(true));
  document.getElementById("btn-toggle-streams")?.addEventListener("click", () => {
    state.showStreamsTable = !state.showStreamsTable;
    render();
  });
  document.getElementById("btn-clear-fmt")?.addEventListener("click", () => {
    state.formatIdOverride = "";
    render();
  });
  document.querySelectorAll<HTMLButtonElement>("[data-pick-format]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.formatIdOverride = btn.dataset.pickFormat!;
      state.selectedPreset = "custom";
      state.activeUserPresetId = null;
      render();
    });
  });

  document.getElementById("btn-toggle-batch")?.addEventListener("click", () => {
    state.batchMode = !state.batchMode;
    render();
  });
  document.getElementById("btn-import-txt")?.addEventListener("click", () => void handleImportTxt());
  document.getElementById("btn-pick-folder")?.addEventListener("click", () => void handlePickFolder(false));
  document.getElementById("btn-open-outdir")?.addEventListener("click", () => {
    if (state.config) void api.openPathInOs(state.config.outputDir);
  });

  document.querySelectorAll<HTMLButtonElement>("[data-recent-dir]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      if (!state.config || !btn.dataset.recentDir) return;
      state.config = await api.saveConfig({ ...state.config, outputDir: btn.dataset.recentDir });
      render();
    });
  });

  document.getElementById("btn-use-clip")?.addEventListener("click", () => {
    if (!state.clipboardSuggestion) return;
    const u = state.clipboardSuggestion.normalized;
    state.clipboardSuggestion = null;
    void handleUrlChanged(u);
  });
  document.getElementById("btn-dismiss-clip")?.addEventListener("click", () => {
    state.clipboardSuggestion = null;
    render();
  });

  document.querySelectorAll<HTMLButtonElement>("[data-preset]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.selectedPreset = btn.dataset.preset as PresetId;
      state.activeUserPresetId = null;
      render();
    });
  });
  document.querySelectorAll<HTMLElement>("[data-user-preset]").forEach((card) => {
    card.addEventListener("click", (e) => {
      if ((e.target as HTMLElement).hasAttribute("data-del-user-preset")) return;
      const up = state.config?.userPresets.find((p) => p.id === card.dataset.userPreset);
      if (!up) return;
      state.selectedPreset = "custom";
      state.activeUserPresetId = up.id;
      state.containerMode = up.containerMode;
      state.resolution = up.resolution;
      state.audioFormat = up.audioFormat;
      render();
    });
  });
  document.querySelectorAll<HTMLButtonElement>("[data-del-user-preset]").forEach((btn) => {
    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      void handleDeleteUserPreset(btn.dataset.delUserPreset!);
    });
  });
  (document.getElementById("inp-new-preset") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.newPresetName = (e.target as HTMLInputElement).value;
  });
  document.getElementById("btn-save-user-preset")?.addEventListener("click", () => void handleSaveUserPreset());

  document.querySelectorAll<HTMLButtonElement>("[data-chapter-idx]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const idx = Number(btn.dataset.chapterIdx);
      const ch = state.preview?.chapters[idx];
      if (!ch) return;
      state.showClipPanel = true;
      state.clip.enabled = true;
      state.clip.startTime = formatDuration(ch.startTime);
      state.clip.endTime = formatDuration(ch.endTime);
      render();
    });
  });

  document.querySelectorAll<HTMLButtonElement>("[data-clip-delta]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const delta = Number(btn.dataset.clipDelta) || 30;
      state.clip.enabled = true;
      if (!state.clip.startTime.trim()) state.clip.startTime = "00:00";
      state.clip.endTime = addSecondsToTimestamp(state.clip.startTime, delta, state.preview?.duration);
      render();
    });
  });

  document.getElementById("btn-toggle-clip")?.addEventListener("click", () => {
    state.showClipPanel = !state.showClipPanel;
    render();
  });

  (document.getElementById("sel-container") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.containerMode = (e.target as HTMLSelectElement).value as ContainerMode;
  });
  (document.getElementById("sel-resolution") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.resolution = (e.target as HTMLSelectElement).value as ResolutionCap;
  });
  (document.getElementById("sel-audio") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.audioFormat = (e.target as HTMLSelectElement).value as AudioFormat;
  });
  (document.getElementById("sel-pl-mode") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.playlistMode = (e.target as HTMLSelectElement).value as PlaylistMode;
    render();
  });
  (document.getElementById("inp-pl-items") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.playlistItems = (e.target as HTMLInputElement).value;
  });
  (document.getElementById("chk-pl-sub") as HTMLInputElement | null)?.addEventListener("change", (e) => {
    state.playlistSubfolder = (e.target as HTMLInputElement).checked;
  });

  (document.getElementById("chk-clip-on") as HTMLInputElement | null)?.addEventListener("change", (e) => {
    state.clip.enabled = (e.target as HTMLInputElement).checked;
  });
  (document.getElementById("inp-clip-start") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.clip.startTime = (e.target as HTMLInputElement).value;
  });
  (document.getElementById("inp-clip-end") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.clip.endTime = (e.target as HTMLInputElement).value;
  });
  (document.getElementById("chk-split-ch") as HTMLInputElement | null)?.addEventListener("change", (e) => {
    state.clip.splitChapters = (e.target as HTMLInputElement).checked;
  });
  (document.getElementById("chk-gif") as HTMLInputElement | null)?.addEventListener("change", (e) => {
    state.clip.exportGif = (e.target as HTMLInputElement).checked;
  });
  (document.getElementById("inp-gif-fps") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.clip.gifFps = Number((e.target as HTMLInputElement).value) || 12;
  });
  (document.getElementById("inp-gif-width") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.clip.gifWidth = Number((e.target as HTMLInputElement).value) || 480;
  });

  document.querySelectorAll<HTMLButtonElement>("[data-qfilter]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.queueFilter = btn.dataset.qfilter as QueueFilter;
      render();
    });
  });
  document.getElementById("btn-pause-all")?.addEventListener("click", async () => {
    state.jobs = await api.pauseAllJobs();
    patchQueueInDom();
  });
  document.getElementById("btn-resume-all")?.addEventListener("click", async () => {
    await api.resumeAllPausedJobs();
  });
  document.getElementById("btn-retry-all")?.addEventListener("click", async () => {
    await api.retryAllFailedJobs();
  });
  document.getElementById("btn-clear-finished")?.addEventListener("click", async () => {
    state.jobs = await api.clearFinishedJobs();
    patchQueueInDom();
  });
  const queueRoot = document.getElementById("queue-cards-root");
  if (queueRoot) bindQueueItemButtons(queueRoot);

  (document.getElementById("inp-tool-file") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.toolInputPath = (e.target as HTMLInputElement).value;
  });
  document.getElementById("btn-pick-media")?.addEventListener("click", async () => {
    const picked = await api.pickMediaFile(state.config?.outputDir);
    if (picked) {
      state.toolInputPath = picked;
      state.toolResult = null;
      render();
    }
  });
  (document.getElementById("sel-tool-op") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.toolOperation = (e.target as HTMLSelectElement).value as MediaToolOp;
    render();
  });
  (document.getElementById("sel-tool-audio") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.toolAudioFormat = (e.target as HTMLSelectElement).value as AudioFormat;
  });
  (document.getElementById("inp-tool-start") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.toolStart = (e.target as HTMLInputElement).value;
  });
  (document.getElementById("inp-tool-end") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.toolEnd = (e.target as HTMLInputElement).value;
  });
  (document.getElementById("inp-tool-fps") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.toolGifFps = Number((e.target as HTMLInputElement).value) || 12;
  });
  (document.getElementById("inp-tool-width") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.toolGifWidth = Number((e.target as HTMLInputElement).value) || 480;
  });
  document.getElementById("btn-run-tool")?.addEventListener("click", () => void handleRunMediaTool());
  if (state.tab === "studio") bindCommonFileButtons(document);

  (document.getElementById("inp-hist-search") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.historySearch = (e.target as HTMLInputElement).value;
    patchHistoryListInDom();
  });
  (document.getElementById("sel-hist-platform") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.historyPlatform = (e.target as HTMLSelectElement).value;
    patchHistoryListInDom();
  });
  document.getElementById("btn-clear-history")?.addEventListener("click", async () => {
    await api.clearHistory();
    state.history = [];
    render();
  });
  const histRoot = document.getElementById("history-list-root");
  if (histRoot) bindHistoryItemButtons(histRoot);

  (document.getElementById("inp-clean-dir") as HTMLInputElement | null)?.addEventListener("input", (e) => {
    state.cleanupDir = (e.target as HTMLInputElement).value;
  });
  (document.getElementById("sel-clean-cat") as HTMLSelectElement | null)?.addEventListener("change", (e) => {
    state.cleanupCategory = (e.target as HTMLSelectElement).value as CleanupCategory;
  });
  (document.getElementById("chk-clean-trash") as HTMLInputElement | null)?.addEventListener("change", (e) => {
    state.cleanupUseTrash = (e.target as HTMLInputElement).checked;
    render();
  });
  document.getElementById("btn-clean-pick")?.addEventListener("click", () => void handlePickFolder(true));
  document.getElementById("btn-clean-scan")?.addEventListener("click", () => void handleRunCleanupScan());
  document.getElementById("btn-clean-all")?.addEventListener("click", () => {
    if (state.cleanupScan) {
      state.cleanupSelected = new Set(state.cleanupScan.files.map((f) => f.path));
      render();
    }
  });
  document.getElementById("btn-clean-none")?.addEventListener("click", () => {
    state.cleanupSelected.clear();
    render();
  });
  document.getElementById("btn-clean-ask")?.addEventListener("click", () => {
    state.cleanupConfirmOpen = true;
    render();
  });
  document.getElementById("btn-clean-cancel")?.addEventListener("click", () => {
    state.cleanupConfirmOpen = false;
    render();
  });
  document.getElementById("btn-clean-confirm")?.addEventListener("click", () => void handleConfirmCleanupDelete());
  document.querySelectorAll<HTMLInputElement>("[data-clean-file]").forEach((chk) => {
    chk.addEventListener("change", () => {
      const p = chk.dataset.cleanFile!;
      if (chk.checked) state.cleanupSelected.add(p);
      else state.cleanupSelected.delete(p);
      render();
    });
  });

  document.getElementById("btn-doc-refresh")?.addEventListener("click", () => void refreshDoctor());
  document.getElementById("btn-doc-ytdlp")?.addEventListener("click", async () => {
    state.doctorBusy = tr("doctor.installYtdlp") + "...";
    render();
    try {
      const res = await api.installYtdlp();
      showToast(res.message);
    } catch (err) {
      showToast(String(err));
    } finally {
      await refreshDoctor();
    }
  });
  document.getElementById("btn-doc-ffmpeg")?.addEventListener("click", async () => {
    state.doctorBusy = tr("doctor.installFfmpeg") + "...";
    render();
    try {
      const res = await api.installFfmpeg();
      showToast(res.message);
    } catch (err) {
      showToast(String(err));
    } finally {
      await refreshDoctor();
    }
  });

  document.getElementById("btn-clear-archive")?.addEventListener("click", async () => {
    try {
      const msg = await api.clearDownloadArchive();
      showToast(msg);
    } catch (err) {
      showToast(String(err));
    }
  });
  document.getElementById("btn-export-backup")?.addEventListener("click", async () => {
    try {
      const path = await api.exportBackupJson();
      if (path) showToast(path);
    } catch (err) {
      showToast(String(err));
    }
  });
  document.getElementById("btn-import-backup")?.addEventListener("click", async () => {
    try {
      const restored = await api.importBackupJson();
      if (restored) {
        state.config = restored;
        state.history = await api.getHistory();
        applyTheme(restored.theme);
        applyLanguage(restored.language);
        showToast(tr("toast.settingsSaved"));
        render();
      }
    } catch (err) {
      showToast(String(err));
    }
  });
  document.getElementById("btn-save-settings")?.addEventListener("click", async () => {
    if (!state.config) return;
    const sponsorCats: string[] = [];
    document.querySelectorAll<HTMLInputElement>("[data-sponsor-cat]").forEach((chk) => {
      if (chk.checked) sponsorCats.push(chk.dataset.sponsorCat!);
    });
    const updated: AppConfig = {
      ...state.config,
      language: (document.getElementById("cfg-language") as HTMLSelectElement).value as LanguageCode,
      sponsorBlock: (document.getElementById("cfg-sponsor") as HTMLInputElement).checked,
      sponsorBlockCategories: sponsorCats,
      subtitles: (document.getElementById("cfg-subs") as HTMLInputElement).checked,
      autoSubtitles: (document.getElementById("cfg-autosubs") as HTMLInputElement).checked,
      keepExternalSrt: (document.getElementById("cfg-srt") as HTMLInputElement).checked,
      embedMetadata: (document.getElementById("cfg-meta") as HTMLInputElement).checked,
      useDownloadArchive: (document.getElementById("cfg-archive") as HTMLInputElement).checked,
      restrictFilenames: (document.getElementById("cfg-restrict") as HTMLInputElement).checked,
      clipboardRadar: (document.getElementById("cfg-radar") as HTMLInputElement).checked,
      radarAutoQueue: (document.getElementById("cfg-radar-auto") as HTMLInputElement).checked,
      closeToTray: (document.getElementById("cfg-tray") as HTMLInputElement).checked,
      openFolderOnComplete: (document.getElementById("cfg-open-done") as HTMLInputElement).checked,
      soundOnComplete: (document.getElementById("cfg-sound") as HTMLInputElement).checked,
      filenameTemplate: (document.getElementById("cfg-tpl") as HTMLSelectElement).value as FilenameTemplatePreset,
      customFilenameTemplate: (document.getElementById("cfg-tpl-custom") as HTMLInputElement).value,
      folderOrganization: (document.getElementById("cfg-folder-org") as HTMLSelectElement).value as FolderOrganization,
      subtitleLangs: (document.getElementById("cfg-sub-langs") as HTMLInputElement).value,
      rateLimit: (document.getElementById("cfg-rate-limit") as HTMLInputElement).value,
      proxyUrl: (document.getElementById("cfg-proxy") as HTMLInputElement).value,
      cookiesBrowser: (document.getElementById("cfg-cookies") as HTMLSelectElement).value as CookiesBrowser,
      playlistMode: (document.getElementById("cfg-pl-mode") as HTMLSelectElement).value as PlaylistMode,
      maxConcurrentDownloads:
        Number((document.getElementById("cfg-concurrent") as HTMLInputElement).value) || 2,
      theme: (document.getElementById("cfg-theme") as HTMLSelectElement).value as ThemeName,
    };
    state.config = await api.saveConfig(updated);
    applyTheme(state.config.theme);
    applyLanguage(state.config.language);
    showToast(tr("toast.settingsSaved"));
    render();
  });
}

function setupGlobalShortcutsAndDrop() {
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && (state.showShortcutsModal || state.commandXrayText !== null)) {
      state.showShortcutsModal = false;
      state.commandXrayText = null;
      render();
      return;
    }
    if (e.ctrlKey && e.key.toLowerCase() === "l") {
      e.preventDefault();
      state.logExpanded = !state.logExpanded;
      render();
    } else if (e.ctrlKey && e.key.toLowerCase() === "k") {
      e.preventDefault();
      state.tab = "download";
      state.batchMode = false;
      render();
      (document.getElementById("url-input") as HTMLInputElement | null)?.focus();
    } else if (e.ctrlKey && e.key >= "1" && e.key <= "7") {
      e.preventDefault();
      const tabs: TabId[] = ["download", "queue", "studio", "history", "cleanup", "doctor", "settings"];
      state.tab = tabs[Number(e.key) - 1];
      if (state.tab === "doctor" && !state.doctor) void refreshDoctor();
      else render();
    } else if (e.key === "?" && document.activeElement?.tagName !== "INPUT" && document.activeElement?.tagName !== "TEXTAREA") {
      state.showShortcutsModal = !state.showShortcutsModal;
      render();
    }
  });

  window.addEventListener("dragover", (e) => {
    e.preventDefault();
    document.getElementById("drop-overlay")?.classList.add("visible");
  });
  window.addEventListener("dragleave", (e) => {
    if (e.relatedTarget === null) {
      document.getElementById("drop-overlay")?.classList.remove("visible");
    }
  });
  window.addEventListener("drop", async (e) => {
    e.preventDefault();
    document.getElementById("drop-overlay")?.classList.remove("visible");
    const text = e.dataTransfer?.getData("text/uri-list") || e.dataTransfer?.getData("text/plain");
    if (text && text.trim()) {
      const urls = await api.extractBatchUrls(text);
      if (urls.length > 1) {
        state.tab = "download";
        state.batchMode = true;
        state.batchInput = urls.map((u) => u.normalized).join("\n");
        showToast(tr("toast.txtImported", { count: urls.length }));
        render();
      } else if (urls.length === 1) {
        state.tab = "download";
        state.batchMode = false;
        await handleUrlChanged(urls[0].normalized);
      }
      return;
    }
    const file = e.dataTransfer?.files?.[0];
    if (file && file.name.toLowerCase().endsWith(".txt")) {
      const content = await file.text();
      const urls = await api.extractBatchUrls(content);
      state.tab = "download";
      state.batchMode = true;
      state.batchInput = urls.map((u) => u.normalized).join("\n");
      showToast(tr("toast.txtImported", { count: urls.length }));
      render();
    }
  });
}

async function bootstrap() {
  try {
    const [cfg, presets, jobs, history, cliUrl, clipUrl] = await Promise.all([
      api.getConfig(),
      api.getPresets(),
      api.listQueue(),
      api.getHistory(),
      api.getInitialCliUrl(),
      api.readClipboardMediaUrl(),
    ]);

    state.config = cfg;
    state.presets = presets;
    state.jobs = jobs;
    state.history = history;
    state.selectedPreset = cfg.defaultPreset;
    state.containerMode = cfg.containerMode;
    state.resolution = cfg.resolution;
    state.audioFormat = cfg.audioFormat;
    state.playlistSubfolder = cfg.playlistSubfolder;
    state.cleanupDir = cfg.outputDir;
    applyTheme(cfg.theme);
    applyLanguage(cfg.language);

    if (cliUrl) {
      state.urlInput = cliUrl;
      await handleUrlChanged(cliUrl);
    } else if (clipUrl) {
      state.clipboardSuggestion = clipUrl;
    }

    await api.onQueueUpdated((updated) => {
      state.jobs = updated;
      patchQueueInDom();
    });
    await api.onHistoryUpdated((updated) => {
      state.history = updated;
      if (state.tab === "history") render();
    });
    await api.onLogLine((ev) => {
      state.logs.push(ev);
      if (state.logs.length > 500) state.logs.shift();
      appendLogToDom(ev);
    });
    await api.onClipboardDetected((analyzed) => {
      state.clipboardSuggestion = analyzed;
      render();
    });
    await api.onDownloadCompleted((job) => {
      if (state.config?.soundOnComplete) playCompletionChime();
      showToast(tr("toast.completed", { title: job.title }));
      if (state.config?.openFolderOnComplete && job.finalFile) {
        void api.revealInFolder(job.finalFile);
      }
    });

    setupGlobalShortcutsAndDrop();
    render();
    void refreshDoctor(true);
  } catch (err) {
    const root = document.getElementById("app");
    if (root) {
      root.innerHTML = `<div style="padding:32px;font-family:sans-serif;">
        <h2>PulseDL — Tauri Desktop Runtime Required</h2>
        <p>Run via <code>npm run tauri dev</code> or launch the compiled desktop executable.</p>
        <pre>${escapeHtml(String(err))}</pre>
      </div>`;
    }
  }
}

void bootstrap();
