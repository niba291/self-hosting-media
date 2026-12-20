import { TEXTS } from "@/config/texts";
import type { MediaSummary, WatchStatus } from "@/interfaces";

export function buildShortBadges(item: MediaSummary, status: WatchStatus): string[] {
  const badges: string[] = [TEXTS.shorts.title];
  if (status !== "none") {
    badges.push(TEXTS.watchStatus[status]);
  }
  if (item.progressPct > 0) {
    badges.push(TEXTS.common.percentSeen(item.progressPct));
  }
  for (const tag of item.tags.slice(0, 2)) {
    badges.push(tag);
  }
  return badges;
}
