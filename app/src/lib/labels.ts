import type { AttemptSummary } from "./commands";

export function modeLabel(mode: AttemptSummary["mode"]): string {
  return {
    mini: "Mini Mock",
    chapter: "Chapter-wise",
    custom: "Custom",
    rank_booster: "Rank Booster",
    revision: "Revision",
    practice: "Practice",
  }[mode];
}

export function formatDuration(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  const secs = seconds % 60;
  return minutes > 0 ? `${minutes}m ${secs}s` : `${secs}s`;
}
