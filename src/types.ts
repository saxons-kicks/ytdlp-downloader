export type Platform =
  | "youtube"
  | "instagram"
  | "tiktok"
  | "twitter_x"
  | "twitch"
  | "soundcloud"
  | "vimeo"
  | "reddit"
  | "generic";

export type PresetId = "whatsapp" | "editing" | "music" | "archive" | "custom";
export type ContainerMode = "mp4_compatible" | "mkv_original" | "audio_only" | "video_only";
export type ResolutionCap = "best" | "uhd2160" | "qhd1440" | "fhd1080" | "hd720" | "sd480";
export type AudioFormat = "mp3" | "m4a" | "opus" | "flac" | "wav";
export type PlaylistMode = "ask" | "single_only" | "full_playlist";
export type CookiesBrowser = "none" | "chrome" | "edge" | "firefox" | "brave" | "opera" | "vivaldi";
export type CleanupCategory = "videos" | "audios" | "temporaries" | "all";
export type FilenameTemplatePreset =
  | "uploader_title"
  | "title_uploader"
  | "date_uploader_title"
  | "title_only"
  | "custom";
export type FolderOrganization = "flat" | "by_platform" | "by_channel";
export type ThemeName = "dark" | "light" | "midnight";
export type LanguageCode = "en" | "pt-BR";
export type JobStatus =
  | "queued"
  | "downloading"
  | "post_processing"
  | "paused"
  | "completed"
  | "failed"
  | "cancelled";

export type MediaToolOp =
  | "extract_audio"
  | "compress_whatsapp"
  | "trim_clip"
  | "convert_gif"
  | "remux_mp4";

export interface UserPreset {
  id: string;
  name: string;
  badge: string;
  containerMode: ContainerMode;
  resolution: ResolutionCap;
  audioFormat: AudioFormat;
  sponsorBlock: boolean;
  subtitles: boolean;
  embedMetadata: boolean;
}

export interface AnalyzedUrl {
  normalized: string;
  platform: Platform;
  platformLabel: string;
  isPlaylist: boolean;
  host: string;
}

export interface PresetDefinition {
  id: PresetId;
  name: string;
  badge: string;
  description: string;
  containerMode: ContainerMode;
  resolution: ResolutionCap;
  audioFormat: AudioFormat;
  normalizeAudio: boolean;
  squareThumbnail: boolean;
  embedMetadata: boolean;
  embedSubs: boolean;
  useArchive: boolean;
}

export interface AppConfig {
  outputDir: string;
  recentDirs: string[];
  defaultPreset: PresetId;
  containerMode: ContainerMode;
  resolution: ResolutionCap;
  audioFormat: AudioFormat;
  sponsorBlock: boolean;
  sponsorBlockCategories: string[];
  subtitles: boolean;
  autoSubtitles: boolean;
  keepExternalSrt: boolean;
  subtitleLangs: string;
  embedMetadata: boolean;
  playlistMode: PlaylistMode;
  playlistSubfolder: boolean;
  useDownloadArchive: boolean;
  cookiesBrowser: CookiesBrowser;
  clipboardRadar: boolean;
  radarAutoQueue: boolean;
  maxConcurrentDownloads: number;
  theme: ThemeName;
  language: LanguageCode;
  restrictFilenames: boolean;
  filenameTemplate: FilenameTemplatePreset;
  customFilenameTemplate: string;
  folderOrganization: FolderOrganization;
  rateLimit: string;
  proxyUrl: string;
  closeToTray: boolean;
  openFolderOnComplete: boolean;
  soundOnComplete: boolean;
  userPresets: UserPreset[];
}

export interface ClipSpec {
  enabled: boolean;
  startTime: string;
  endTime: string;
  splitChapters: boolean;
  exportGif: boolean;
  gifFps: number;
  gifWidth: number;
}

export interface DownloadRequest {
  url: string;
  outputDir: string;
  preset: PresetId;
  containerMode: ContainerMode;
  resolution: ResolutionCap;
  audioFormat: AudioFormat;
  playlistMode: PlaylistMode;
  playlistItems: string | null;
  playlistSubfolder: boolean;
  sponsorBlock: boolean;
  sponsorBlockCategories: string[];
  subtitles: boolean;
  autoSubtitles: boolean;
  keepExternalSrt: boolean;
  subtitleLangs: string;
  embedMetadata: boolean;
  useDownloadArchive: boolean;
  cookiesBrowser: CookiesBrowser;
  restrictFilenames: boolean;
  filenameTemplate: FilenameTemplatePreset;
  customFilenameTemplate: string;
  folderOrganization: FolderOrganization;
  rateLimit: string;
  proxyUrl: string;
  formatIdOverride: string | null;
  thumbnailOnly: boolean;
  clip: ClipSpec;
}

export interface ChapterInfo {
  title: string;
  startTime: number;
  endTime: number;
}

export interface PlaylistEntryPreview {
  index: number;
  title: string;
  duration: number | null;
  url: string | null;
}

export interface FormatStreamInfo {
  formatId: string;
  ext: string;
  resolution: string;
  fps: number | null;
  vcodec: string;
  acodec: string;
  filesize: number | null;
  tbr: number | null;
  note: string;
}

export interface MediaPreview {
  url: string;
  title: string;
  uploader: string;
  platform: Platform;
  platformLabel: string;
  thumbnail: string | null;
  duration: number | null;
  isPlaylist: boolean;
  playlistCount: number;
  playlistEntries: PlaylistEntryPreview[];
  availableHeights: number[];
  formats: FormatStreamInfo[];
  chapters: ChapterInfo[];
  filesizeEstimate: number | null;
}

export interface FriendlyError {
  title: string;
  message: string;
  suggestion: string;
}

export interface DownloadJob {
  id: string;
  url: string;
  title: string;
  uploader: string;
  thumbnail: string | null;
  platform: Platform;
  platformLabel: string;
  preset: PresetId;
  outputDir: string;
  status: JobStatus;
  phaseLabel: string;
  percent: number;
  speed: string;
  eta: string;
  downloaded: string;
  total: string;
  finalFile: string | null;
  error: FriendlyError | null;
  createdAt: string;
  request: DownloadRequest;
}

export interface LogEvent {
  jobId: string | null;
  timestamp: string;
  level: string;
  text: string;
}

export interface HistoryEntry {
  id: string;
  url: string;
  title: string;
  uploader: string;
  platform: Platform;
  platformLabel: string;
  preset: PresetId;
  outputDir: string;
  filePath: string | null;
  fileSizeBytes: number | null;
  status: string;
  createdAt: string;
  isPlaylist: boolean;
}

export interface CleanupCandidate {
  path: string;
  name: string;
  sizeBytes: number;
  extension: string;
}

export interface CleanupScanResult {
  directory: string;
  category: CleanupCategory;
  files: CleanupCandidate[];
  totalBytes: number;
}

export interface CleanupDeleteResult {
  deletedCount: number;
  freedBytes: number;
  usedTrash: boolean;
  failed: string[];
}

export interface ToolHealth {
  name: string;
  found: boolean;
  version: string | null;
  path: string | null;
  note: string;
}

export interface DoctorReport {
  ytdlp: ToolHealth;
  ffmpeg: ToolHealth;
  ffprobe: ToolHealth;
  jsRuntime: ToolHealth;
  outputDirWritable: boolean;
  outputDir: string;
  freeDiskBytes: number | null;
  osLabel: string;
}

export interface ActionMessage {
  ok: boolean;
  message: string;
  path: string | null;
}

export interface MediaToolRequest {
  inputPath: string;
  outputDir: string | null;
  operation: MediaToolOp;
  audioFormat: AudioFormat;
  startTime: string;
  endTime: string;
  gifFps: number;
  gifWidth: number;
}

export interface MediaToolResult {
  ok: boolean;
  outputPath: string;
  outputSizeBytes: number;
  message: string;
}
