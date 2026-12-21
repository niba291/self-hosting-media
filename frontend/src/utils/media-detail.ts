import { TEXTS } from "@/config/texts";
import type {
  DetailContentTab,
  EpisodeGroups,
  MediaDetail,
  MediaSummary,
  PlayTarget,
  SeasonSummary,
  SortOrder,
  Tag,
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

export function filterEpisodesByTag(
  episodes: MediaSummary[],
  tag: string | undefined,
): MediaSummary[] {
  if (!tag) {
    return episodes;
  }
  return episodes.filter((episode) => episode.tags.includes(tag));
}

export function collectEpisodeTags(episodes: MediaSummary[]): Tag[] {
  const counts = new Map<string, number>();
  for (const episode of episodes) {
    for (const tag of episode.tags) {
      counts.set(tag, (counts.get(tag) ?? 0) + 1);
    }
  }
  return [...counts.entries()]
    .sort(([nameA, countA], [nameB, countB]) => {
      if (countA !== countB) {
        return countB - countA;
      }
      const lowerA = nameA.toLowerCase();
      const lowerB = nameB.toLowerCase();
      if (lowerA !== lowerB) {
        return lowerA < lowerB ? -1 : 1;
      }
      if (nameA === nameB) {
        return 0;
      }
      return nameA < nameB ? -1 : 1;
    })
    .map(([name, count], index) => ({ id: index + 1, name, count }));
}

function normalizeTagName(value: string): string {
  return value.trim().replace(/\s+/g, " ").toLowerCase();
}

export function isCollectionNameTag(tag: string, collectionTitle: string): boolean {
  return normalizeTagName(tag) === normalizeTagName(collectionTitle);
}

export function visibleCollectionTags<T extends { name: string }>(
  tags: T[],
  collectionTitle: string,
): T[] {
  return tags.filter((tag) => !isCollectionNameTag(tag.name, collectionTitle));
}

export function sortEpisodes(episodes: MediaSummary[], order: SortOrder): MediaSummary[] {
  if (order === "asc") {
    return episodes;
  }
  return [...episodes].reverse();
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
