import type { Href } from "expo-router";
import { TEXTS } from "@/config/texts";
import {
  absoluteMediaUrl,
  mediaBannerUrl,
  mediaThumbnailUrl,
  type MediaSummary,
  type SeasonSummary,
} from "@/utils/api";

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

export function playerHref(id: number): Href {
  return { pathname: "/player/[id]", params: { id: String(id) } };
}

export function containerHref(id: number): Href {
  return { pathname: "/media/[id]", params: { id: String(id) } };
}

export function mediaHref(item: Pick<MediaSummary, "id" | "isContainer">): Href {
  return item.isContainer ? containerHref(item.id) : playerHref(item.id);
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
