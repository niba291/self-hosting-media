import { getApiUrl } from "@/config/env";
import { TEXTS } from "@/config/texts";

export type WatchStatus = "none" | "watching" | "watched" | "dropped";
export type MediaSort = "title" | "added" | "year" | "lastWatched";
export type SortOrder = "asc" | "desc";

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
  /** Poster endpoint (relative to API_URL); same target as thumbnailUrl. */
  posterUrl: string | null;
  /** Backdrop endpoint (relative to API_URL) for detail headers. */
  backdropUrl: string | null;
  /** Series containers only: total episodes across seasons. */
  episodeCount: number | null;
  /** Series containers only: seasons that have episodes. */
  seasonCount: number | null;
  tags: string[];
  progressPct: number;
  watchStatus: WatchStatus;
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
  excludeContainerIds?: number[];
}

export interface RequestOptions {
  timeoutMs?: number;
  signal?: AbortSignal;
}

export class ApiError extends Error {
  readonly code: string;
  readonly status: number;

  constructor(message: string, code: string, status: number) {
    super(message);
    this.name = "ApiError";
    this.code = code;
    this.status = status;
  }
}

const DEFAULT_TIMEOUT_MS = 10_000;

type QueryScalar = string | number | boolean;
type QueryValue = QueryScalar | null | undefined | readonly QueryScalar[];

function buildQuery(params: Record<string, QueryValue>): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value === null || value === undefined || value === "") {
      continue;
    }
    if (Array.isArray(value)) {
      for (const item of value) {
        if (item === "") {
          continue;
        }
        search.append(key, String(item));
      }
      continue;
    }
    search.append(key, String(value));
  }
  const query = search.toString();
  return query.length > 0 ? `?${query}` : "";
}

function isErrorPayload(value: unknown): value is { error: string; message?: string } {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const candidate = value as { error?: unknown; message?: unknown };
  return typeof candidate.error === "string";
}

async function toApiError(response: Response): Promise<ApiError> {
  const fallbackMessage = TEXTS.api.httpError(response.status);
  let code = `http_${response.status}`;
  let message = fallbackMessage;
  try {
    const payload: unknown = await response.json();
    if (isErrorPayload(payload)) {
      code = payload.error;
      if (typeof payload.message === "string" && payload.message.length > 0) {
        message = payload.message;
      }
    }
  } catch {
    message = fallbackMessage;
  }
  return new ApiError(message, code, response.status);
}

interface RequestConfig extends RequestOptions {
  method?: "GET" | "POST" | "PATCH" | "PUT" | "DELETE";
  body?: unknown;
}

async function request<T>(path: string, config: RequestConfig = {}): Promise<T> {
  const controller = new AbortController();
  const externalSignal = config.signal;
  let timedOut = false;
  const timeout = setTimeout(() => {
    timedOut = true;
    controller.abort();
  }, config.timeoutMs ?? DEFAULT_TIMEOUT_MS);
  const forwardAbort = () => controller.abort();
  externalSignal?.addEventListener("abort", forwardAbort);

  try {
    const headers: Record<string, string> = { Accept: "application/json" };
    const init: RequestInit = {
      method: config.method ?? "GET",
      headers,
      signal: controller.signal,
    };
    if (config.body !== undefined) {
      headers["Content-Type"] = "application/json";
      init.body = JSON.stringify(config.body);
    }
    const response = await fetch(`${getApiUrl()}${path}`, init);
    if (!response.ok) {
      throw await toApiError(response);
    }
    if (response.status === 204) {
      return undefined as T;
    }
    return (await response.json()) as T;
  } catch (error) {
    if (error instanceof ApiError) {
      throw error;
    }
    if (timedOut) {
      throw new ApiError(TEXTS.api.timeout, "timeout", 0);
    }
    if (externalSignal?.aborted) {
      throw new ApiError(TEXTS.api.aborted, "aborted", 0);
    }
    throw new ApiError(TEXTS.api.networkError, "network_error", 0);
  } finally {
    clearTimeout(timeout);
    externalSignal?.removeEventListener("abort", forwardAbort);
  }
}

export function getHealth(options?: RequestOptions): Promise<HealthResponse> {
  return request<HealthResponse>("/api/health", options);
}

export function listMedia(params: ListMediaParams = {}, options?: RequestOptions): Promise<PaginatedMedia> {
  const query = buildQuery({
    tag: params.tag,
    q: params.q,
    status: params.status,
    favorite: params.favorite,
    parentId: params.parentId,
    topLevel: params.topLevel,
    includeContainers: params.includeContainers,
    onlyContainers: params.onlyContainers,
    excludeContainerIds: params.excludeContainerIds,
    sort: params.sort,
    order: params.order,
    page: params.page,
    pageSize: params.pageSize,
  });
  return request<PaginatedMedia>(`/api/media${query}`, options);
}

export function getMedia(id: number, options?: RequestOptions): Promise<MediaDetail> {
  return request<MediaDetail>(`/api/media/${id}`, options);
}

export type ListLibraryParams = Omit<ListMediaParams, "topLevel" | "parentId" | "includeContainers">;

/** Library of top-level entities (movies, series, shorts, videos) — never episodes. */
export function listLibrary(params: ListLibraryParams = {}, options?: RequestOptions): Promise<PaginatedMedia> {
  const query = buildQuery({
    tag: params.tag,
    q: params.q,
    status: params.status,
    favorite: params.favorite,
    excludeContainerIds: params.excludeContainerIds,
    sort: params.sort,
    order: params.order,
    page: params.page,
    pageSize: params.pageSize,
  });
  return request<PaginatedMedia>(`/api/library${query}`, options);
}

export function getLibrary(id: number, options?: RequestOptions): Promise<MediaDetail> {
  return request<MediaDetail>(`/api/library/${id}`, options);
}

export function listLibraryContainers(options?: RequestOptions): Promise<LibraryContainersResponse> {
  return request<LibraryContainersResponse>("/api/library/containers", options);
}

export function listShorts(params: ListShortsParams = {}, options?: RequestOptions): Promise<PaginatedMedia> {
  const query = buildQuery({
    page: params.page,
    pageSize: params.pageSize,
    seed: params.seed,
    excludeContainerIds: params.excludeContainerIds,
  });
  return request<PaginatedMedia>(`/api/shorts${query}`, options);
}

export function continueWatching(
  params: ContinueWatchingParams = {},
  options?: RequestOptions,
): Promise<ContinueWatchingResponse> {
  const query = buildQuery({
    limit: params.limit,
    excludeContainerIds: params.excludeContainerIds,
  });
  return request<ContinueWatchingResponse>(`/api/continue-watching${query}`, options);
}

export function putWatchState(
  id: number,
  positionSecs: number,
  durationSecs: number,
  options?: RequestOptions,
): Promise<WatchState> {
  return request<WatchState>(`/api/media/${id}/watch-state`, {
    ...options,
    method: "PUT",
    body: { positionSecs, durationSecs },
  });
}

export function patchWatchState(id: number, body: WatchStatePatch, options?: RequestOptions): Promise<WatchState> {
  return request<WatchState>(`/api/media/${id}/watch-state`, { ...options, method: "PATCH", body });
}

export function listTags(params: TagListParams = {}, options?: RequestOptions): Promise<TagList> {
  const query = buildQuery({ excludeContainerIds: params.excludeContainerIds });
  return request<TagList>(`/api/tags${query}`, options);
}

/** Resolve a server-relative media URL (poster/backdrop) to an absolute one. */
export function absoluteMediaUrl(url: string | null | undefined): string | null {
  if (!url) {
    return null;
  }
  if (url.startsWith("http://") || url.startsWith("https://")) {
    return url;
  }
  const base = getApiUrl();
  return url.startsWith("/") ? `${base}${url}` : `${base}/${url}`;
}

export function mediaThumbnailUrl(id: number): string {
  return `${getApiUrl()}/api/media/${id}/thumbnail`;
}

export function mediaBannerUrl(id: number): string {
  return `${getApiUrl()}/api/media/${id}/banner`;
}

export function mediaStreamUrl(id: number): string {
  return `${getApiUrl()}/api/media/${id}/stream`;
}
