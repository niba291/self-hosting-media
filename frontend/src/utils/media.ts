import type { Href } from "expo-router";
import { absoluteMediaUrl, mediaBannerUrl, mediaThumbnailUrl } from "@/api";
import { TEXTS } from "@/config/texts";
import type { MediaSummary, PlayerContext, SeasonSummary } from "@/interfaces";

export function clampProgress(pct: number): number {
  if (!Number.isFinite(pct)) {
    return 0;
  }
  return Math.min(100, Math.max(0, pct));
}

export function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}

export function posterUri(item: Pick<MediaSummary, "id" | "posterUrl">): string {
  return absoluteMediaUrl(item.posterUrl) ?? mediaThumbnailUrl(item.id);
}

export function bannerUri(item: Pick<MediaSummary, "id" | "backdropUrl">): string {
  return absoluteMediaUrl(item.backdropUrl) ?? mediaBannerUrl(item.id);
}

export function parseMediaId(raw: string | string[] | undefined): number | null {
  const value = Array.isArray(raw) ? raw[0] : raw;
  if (value === undefined || !/^[0-9]+$/.test(value.trim())) {
    return null;
  }
  const parsed = Number(value.trim());
  if (!Number.isSafeInteger(parsed) || parsed <= 0) {
    return null;
  }
  return parsed;
}

export function playerHref(id: number, context?: PlayerContext): Href {
  const params: { id: string; source?: string; tag?: string; q?: string } = { id: String(id) };
  if (context?.source) {
    params.source = context.source;
  }
  if (context?.tag) {
    params.tag = context.tag;
  }
  if (context?.q) {
    params.q = context.q;
  }
  return { pathname: "/player/[id]", params };
}

export function isWithinPlayerWindow(
  index: number,
  activeIndex: number,
  total: number,
  radius = 1,
): boolean {
  if (total <= 0 || radius < 0) {
    return false;
  }
  if (index < 0 || index >= total || activeIndex < 0 || activeIndex >= total) {
    return false;
  }
  const raw = Math.abs(index - activeIndex);
  const distance = Math.min(raw, total - raw);
  return distance <= radius;
}

export function containerHref(id: number): Href {
  return { pathname: "/media/[id]", params: { id: String(id) } };
}

export function libraryDetailHref(id: number): Href {
  return { pathname: "/library/[id]", params: { id: String(id) } } as Href;
}

export function mediaHref(
  item: Pick<MediaSummary, "id" | "isContainer">,
  context?: PlayerContext,
): Href {
  return item.isContainer ? containerHref(item.id) : playerHref(item.id, context);
}

export function groupEpisodesBySeason(episodes: MediaSummary[]): SeasonSummary[] {
  const grouped = new Map<number, MediaSummary[]>();
  for (const episode of episodes) {
    const season = episode.seasonNumber ?? 1;
    const list = grouped.get(season) ?? [];
    list.push(episode);
    grouped.set(season, list);
  }
  return [...grouped.entries()]
    .sort(([a], [b]) => Number(a === 0) - Number(b === 0) || a - b)
    .map(([seasonNumber, seasonEpisodes]) => ({ seasonNumber, title: null, episodes: seasonEpisodes }));
}

export function episodeLabel(episode: MediaSummary): string {
  if (episode.seasonNumber !== null && episode.episodeNumber !== null) {
    return TEXTS.detail.seasonEpisodeLabel(episode.seasonNumber, episode.episodeNumber);
  }
  if (episode.episodeNumber !== null) {
    return TEXTS.detail.episodeLabel(episode.episodeNumber);
  }
  return TEXTS.detail.episodeFallbackLabel;
}
