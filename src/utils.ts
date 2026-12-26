import type { HistoryEntry } from "./types";

export function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes == null || !Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let val = bytes;
  let idx = 0;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx++;
  }
  return `${val.toFixed(idx === 0 ? 0 : val >= 100 ? 0 : 1)} ${units[idx]}`;
}

export function formatDuration(seconds: number | null | undefined): string {
  if (seconds == null || !Number.isFinite(seconds) || seconds < 0) return "—";
  const total = Math.floor(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const mm = String(m).padStart(2, "0");
  const ss = String(s).padStart(2, "0");
  return h > 0 ? `${String(h).padStart(2, "0")}:${mm}:${ss}` : `${mm}:${ss}`;
}

export function parseTimestampToSeconds(raw: string): number | null {
  const trimmed = raw.trim();
  if (!trimmed) return 0;
  if (!isValidTimestampInput(trimmed)) return null;
  const parts = trimmed.split(":").map(Number);
  if (parts.some((n) => Number.isNaN(n))) return null;
  if (parts.length === 1) return parts[0];
  if (parts.length === 2) return parts[0] * 60 + parts[1];
  if (parts.length === 3) return parts[0] * 3600 + parts[1] * 60 + parts[2];
  return null;
}

export function addSecondsToTimestamp(startRaw: string, deltaSeconds: number, maxDuration?: number | null): string {
  const base = parseTimestampToSeconds(startRaw) ?? 0;
  let next = Math.max(0, base + deltaSeconds);
  if (maxDuration && Number.isFinite(maxDuration) && maxDuration > 0) {
    next = Math.min(next, Math.floor(maxDuration));
  }
  return formatDuration(next);
}

export function formatDateShort(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleString("pt-BR", {
    day: "2-digit",
    month: "2-digit",
    year: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function isValidTimestampInput(value: string): boolean {
  const trimmed = value.trim();
  if (!trimmed) return true;
  return /^(\d{1,2}:)?(\d{1,2}:)?\d{1,2}(\.\d{1,3})?$/.test(trimmed);
}

export function isValidPlaylistRange(value: string): boolean {
  const trimmed = value.trim();
  if (!trimmed) return true;
  return /^[0-9,\-:]+$/.test(trimmed);
}

export function isSafeHttpUrl(url: string | null | undefined): boolean {
  if (!url) return false;
  try {
    const parsed = new URL(url);
    return parsed.protocol === "https:" || parsed.protocol === "http:";
  } catch {
    return false;
  }
}

export interface HistoryStats {
  totalCount: number;
  totalBytes: number;
  topPlatform: string;
}

export function computeHistoryStats(entries: HistoryEntry[]): HistoryStats {
  let totalBytes = 0;
  const counts = new Map<string, number>();
  for (const e of entries) {
    if (e.fileSizeBytes && Number.isFinite(e.fileSizeBytes)) {
      totalBytes += e.fileSizeBytes;
    }
    counts.set(e.platformLabel, (counts.get(e.platformLabel) ?? 0) + 1);
  }
  let topPlatform = "—";
  let topCount = 0;
  for (const [label, c] of counts.entries()) {
    if (c > topCount) {
      topCount = c;
      topPlatform = label;
    }
  }
  return { totalCount: entries.length, totalBytes, topPlatform };
}

export function playCompletionChime() {
  try {
    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;
    const ctx = new AudioCtx();
    const now = ctx.currentTime;
    const notes = [587.33, 880.0];
    notes.forEach((freq, i) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(freq, now + i * 0.11);
      gain.gain.setValueAtTime(0.001, now + i * 0.11);
      gain.gain.exponentialRampToValueAtTime(0.08, now + i * 0.11 + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + i * 0.11 + 0.22);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now + i * 0.11);
      osc.stop(now + i * 0.11 + 0.24);
    });
  } catch {
    // Ignore audio context errors in restricted environments
  }
}

export function platformAccent(platform: string): string {
  switch (platform) {
    case "youtube":
      return "#ef4444";
    case "instagram":
      return "#e1306c";
    case "tiktok":
      return "#14b8a6";
    case "twitter_x":
      return "#38bdf8";
    case "twitch":
      return "#a855f7";
    case "soundcloud":
      return "#f97316";
    case "vimeo":
      return "#0ea5e9";
    case "reddit":
      return "#ff4500";
    default:
      return "#6366f1";
  }
}
