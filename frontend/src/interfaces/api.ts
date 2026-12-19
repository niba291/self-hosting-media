export type WatchStatus = "none" | "watching" | "watched" | "dropped";
export type MediaSort = "title" | "added" | "year" | "lastWatched";
export type SortOrder = "asc" | "desc";
export type DetailSort = "episode" | "title" | "year";

export interface Tag {
  id: number;
  name: string;
  count?: number;
}

export interface WatchState {
  positionSecs: number;
  durationSecs: number | null;
  status: WatchStatus;
  favorite: boolean;
  updatedAt: string;
}

export interface MediaSummary {
  id: number;
  title: string;
  year: number | null;
  episodeNumber: number | null;
  seasonNumber: number | null;
  parentId: number | null;
  parentTitle: string | null;
  isContainer: boolean;
  available: boolean;
  durationSecs: number | null;
  description: string | null;
  thumbnailUrl: string | null;
  posterUrl: string | null;
  backdropUrl: string | null;
  episodeCount: number | null;
  seasonCount: number | null;
  tags: string[];
  progressPct: number;
  watchStatus: WatchStatus;
  favorite: boolean;
}

export interface SeasonSummary {
  seasonNumber: number;
  title: string | null;
  episodes: MediaSummary[];
}

export interface MediaDetail extends MediaSummary {
  path: string;
  ratingUrl: string | null;
  bannerUrl: string | null;
  sizeBytes: number | null;
  watchState: WatchState;
  episodes: MediaSummary[];
  seasons: SeasonSummary[];
}

export interface PaginatedMedia {
  items: MediaSummary[];
  total: number;
  page: number;
  pageSize: number;
  hasMore: boolean;
}

export type MediaList = PaginatedMedia;
export type ShortsList = PaginatedMedia;

export interface ContinueWatchingItem {
  media: MediaSummary;
  positionSecs: number;
  durationSecs: number;
  progressPct: number;
  updatedAt: string;
}

export interface ContinueWatchingResponse {
  items: ContinueWatchingItem[];
}

export interface HealthResponse {
  status: string;
  version: string;
  database: string;
  mediaRoot: string;
}

export interface TagList {
  items: Tag[];
}

export interface LibraryContainer {
  id: number;
  title: string;
  parentId: number | null;
}

export interface LibraryContainersResponse {
  items: LibraryContainer[];
}

export interface WatchStatePatch {
  status?: WatchStatus;
  favorite?: boolean;
}

export interface ListMediaParams {
  tag?: string | string[];
  q?: string;
  status?: WatchStatus;
  favorite?: boolean;
  parentId?: number;
  topLevel?: boolean;
  includeContainers?: boolean;
  onlyContainers?: boolean;
  excludeContainerIds?: number[];
  sort?: MediaSort;
  order?: SortOrder;
  page?: number;
  pageSize?: number;
}

export interface ListShortsParams {
  page?: number;
  pageSize?: number;
  seed?: string | number;
  excludeContainerIds?: number[];
}

export interface ContinueWatchingParams {
  limit?: number;
  excludeContainerIds?: number[];
}

export interface TagListParams {
  favorite?: boolean;
  includeContainers?: boolean;
  onlyContainers?: boolean;
  excludeContainerIds?: number[];
}

export type ListLibraryParams = Omit<ListMediaParams, "topLevel" | "parentId" | "includeContainers">;

export interface RequestOptions {
  timeoutMs?: number;
  signal?: AbortSignal;
}

type QueryScalar = string | number | boolean;
export type QueryValue = QueryScalar | null | undefined | readonly QueryScalar[];

export interface RequestConfig extends RequestOptions {
  method?: "GET" | "POST" | "PATCH" | "PUT" | "DELETE";
  body?: unknown;
}
