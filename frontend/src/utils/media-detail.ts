import { TEXTS } from "@/config/texts";
import type {
  DetailContentTab,
  DetailSort,
  EpisodeGroups,
  MediaDetail,
  MediaSummary,
  PlayTarget,
  SeasonSummary,
  SortOrder,
} from "@/interfaces";
import { groupEpisodesBySeason } from "@/utils/media";

export function resolveDetailSeasons(detail: Pick<MediaDetail, "seasons" | "episodes">): SeasonSummary[] {
  return detail.seasons.length > 0 ? detail.seasons : groupEpisodesBySeason(detail.episodes);
}

export function resolveActiveSeasonNumber(seasons: SeasonSummary[], selectedSeason: number | null): number | null {
  if (selectedSeason !== null && seasons.some((season) => season.seasonNumber === selectedSeason)) {
    return selectedSeason;
  }
  return (
    seasons.find((season) => season.episodes.some((episode) => episode.watchStatus === "watching"))?.seasonNumber ??
    seasons.find((season) => season.seasonNumber !== 0)?.seasonNumber ??
    seasons[0]?.seasonNumber ??
    null
  );
}

export function resolveActiveEpisodes(
  detail: Pick<MediaDetail, "episodes">,
  seasons: SeasonSummary[],
  activeSeason: number | null,
): MediaSummary[] {
  const activeSeasonData = seasons.find((season) => season.seasonNumber === activeSeason) ?? null;
  return activeSeasonData?.episodes ?? detail.episodes;
}

export function filterEpisodesByTitle(episodes: MediaSummary[], search: string): MediaSummary[] {
  const normalized = search.trim().toLowerCase();
  if (normalized.length === 0) {
    return episodes;
  }
  return episodes.filter((episode) => episode.title.toLowerCase().includes(normalized));
}

type DetailSortValue = number | string | null;

function detailSortValue(episode: MediaSummary, sort: DetailSort): DetailSortValue {
  if (sort === "title") {
    return episode.title.toLowerCase();
  }
  if (sort === "year") {
    return episode.year;
  }
  return episode.episodeNumber;
}

function compareDetailValues(a: DetailSortValue, b: DetailSortValue): number {
  if (typeof a === "string" && typeof b === "string") {
    return a.localeCompare(b, "es", { sensitivity: "base" });
  }
  return (a as number) - (b as number);
}

export function sortEpisodes(
  episodes: MediaSummary[],
  sort: DetailSort,
  order: SortOrder,
): MediaSummary[] {
  const direction = order === "asc" ? 1 : -1;
  return episodes
    .map((episode, index) => ({ episode, index, value: detailSortValue(episode, sort) }))
    .sort((a, b) => {
      if (a.value === null && b.value === null) {
        return a.index - b.index;
      }
      if (a.value === null) {
        return 1;
      }
      if (b.value === null) {
        return -1;
      }
      const diff = compareDetailValues(a.value, b.value);
      return diff !== 0 ? diff * direction : a.index - b.index;
    })
    .map((entry) => entry.episode);
}

export function splitEpisodes(episodes: MediaSummary[]): EpisodeGroups {
  return {
    containers: episodes.filter((episode) => episode.isContainer),
    videos: episodes.filter((episode) => !episode.isContainer),
  };
}

export function resolveContentTab(
  containersCount: number,
  videosCount: number,
  requestedTab: DetailContentTab,
): DetailContentTab {
  const showContentTabs = containersCount > 0 && videosCount > 0;
  if (requestedTab === "videos" && videosCount > 0 && showContentTabs) {
    return "videos";
  }
  return containersCount > 0 ? "containers" : "videos";
}

export function chunkItems<T>(items: T[], size: number): T[][] {
  if (size <= 0) {
    return [];
  }
  const chunks: T[][] = [];
  for (let index = 0; index < items.length; index += size) {
    chunks.push(items.slice(index, index + size));
  }
  return chunks;
}

export function resolvePlayTarget(episodes: MediaSummary[]): PlayTarget {
  const resumeEpisode = episodes.find((episode) => episode.watchStatus === "watching" && episode.available);
  const firstAvailableEpisode = episodes.find((episode) => episode.available) ?? null;
  const target = resumeEpisode ?? firstAvailableEpisode;
  return {
    target,
    label: resumeEpisode ? TEXTS.detail.continueWatching : TEXTS.detail.watch,
  };
}
