import { describe, expect, it } from "vitest";
import type { HistoryEntry } from "./types";
import {
  addSecondsToTimestamp,
  computeHistoryStats,
  escapeHtml,
  formatBytes,
  formatDuration,
  isSafeHttpUrl,
  isValidPlaylistRange,
  isValidTimestampInput,
  parseTimestampToSeconds,
  platformAccent,
} from "./utils";

describe("PulseDL frontend utils", () => {
  it("escapes HTML to prevent XSS in video metadata", () => {
    expect(escapeHtml(`<script>alert("x")</script> & 'ok'`)).toBe(
      "&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &#39;ok&#39;",
    );
  });

  it("formats bytes cleanly across units", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1024 * 1024 * 12.5)).toBe("12.5 MB");
    expect(formatBytes(null)).toBe("—");
  });

  it("formats durations into MM:SS and HH:MM:SS", () => {
    expect(formatDuration(65)).toBe("01:05");
    expect(formatDuration(3661)).toBe("01:01:01");
    expect(formatDuration(undefined)).toBe("—");
  });

  it("parses and increments clip timestamps safely with duration cap", () => {
    expect(parseTimestampToSeconds("01:30")).toBe(90);
    expect(parseTimestampToSeconds("01:02:03")).toBe(3723);
    expect(parseTimestampToSeconds("bad")).toBeNull();
    expect(addSecondsToTimestamp("00:50", 30)).toBe("01:20");
    expect(addSecondsToTimestamp("01:40", 60, 110)).toBe("01:50");
  });

  it("validates clip timestamps and playlist item ranges", () => {
    expect(isValidTimestampInput("")).toBe(true);
    expect(isValidTimestampInput("01:25")).toBe(true);
    expect(isValidTimestampInput("1:02:03.5")).toBe(true);
    expect(isValidTimestampInput("abc")).toBe(false);

    expect(isValidPlaylistRange("1-5,8,10:12")).toBe(true);
    expect(isValidPlaylistRange("1;whoami")).toBe(false);
  });

  it("only allows http/https URLs for thumbnails", () => {
    expect(isSafeHttpUrl("https://i.ytimg.com/vi/abc/maxresdefault.jpg")).toBe(true);
    expect(isSafeHttpUrl("javascript:alert(1)")).toBe(false);
    expect(isSafeHttpUrl("file:///C:/secret.png")).toBe(false);
  });

  it("computes history statistics accurately", () => {
    const entries: HistoryEntry[] = [
      {
        id: "1",
        url: "https://youtu.be/a",
        title: "A",
        uploader: "U",
        platform: "youtube",
        platformLabel: "YouTube",
        preset: "whatsapp",
        outputDir: "C:\\Downloads",
        filePath: null,
        fileSizeBytes: 1000,
        status: "completed",
        createdAt: "2026-12-25T00:00:00Z",
        isPlaylist: false,
      },
      {
        id: "2",
        url: "https://youtu.be/b",
        title: "B",
        uploader: "U",
        platform: "youtube",
        platformLabel: "YouTube",
        preset: "music",
        outputDir: "C:\\Downloads",
        filePath: null,
        fileSizeBytes: 2500,
        status: "completed",
        createdAt: "2026-12-25T00:00:00Z",
        isPlaylist: false,
      },
      {
        id: "3",
        url: "https://tiktok.com/@a/video/1",
        title: "C",
        uploader: "T",
        platform: "tiktok",
        platformLabel: "TikTok",
        preset: "whatsapp",
        outputDir: "C:\\Downloads",
        filePath: null,
        fileSizeBytes: 500,
        status: "completed",
        createdAt: "2026-12-25T00:00:00Z",
        isPlaylist: false,
      },
    ];
    const stats = computeHistoryStats(entries);
    expect(stats.totalCount).toBe(3);
    expect(stats.totalBytes).toBe(4000);
    expect(stats.topPlatform).toBe("YouTube");
  });

  it("maps platform accent colors with fallback", () => {
    expect(platformAccent("youtube")).toBe("#ef4444");
    expect(platformAccent("twitch")).toBe("#a855f7");
    expect(platformAccent("unknown")).toBe("#6366f1");
  });
});
