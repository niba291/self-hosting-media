import { API_URL } from "@/config/env";
import { TEXTS } from "@/config/texts";

export type MediaKind = "movie" | "series" | "short" | "video";
export type WatchStatus = "none" | "watching" | "watched" | "dropped";
export type NsfwFilter = "include" | "only" | "exclude";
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
  kind: MediaKind;
  year: number | null;
  nsfw: boolean;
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

export interface DeleteMediaResponse {
  id: number;
  deleted: boolean;
}

export interface ScanResult {
  runId: number;
  found: number;
  created: number;
  updated: number;
  missing: number;
  errors: number;
  durationMs: number;
  message: string | null;
}

export interface ScanRun {
  id: number;
  startedAt: string;
  endedAt: string | null;
  found: number;
  created: number;
  updated: number;
  missing: number;
  errors: number;
  message: string | null;
}

export interface ScanStatus {
  running: boolean;
  lastRun: ScanRun | null;
}

export interface TagList {
  items: Tag[];
}

export interface UpdateMediaInput {
  title?: string;
  description?: string;
  kind?: MediaKind;
  nsfw?: boolean;
  ratingUrl?: string;
  tags?: string[];
  seasonNumber?: number | null;
  episodeNumber?: number | null;
}

export interface WatchStatePatch {
  status?: WatchStatus;
  favorite?: boolean;
}

export interface ListMediaParams {
  kind?: MediaKind | MediaKind[];
  tag?: string | string[];
  /** Folder category key (e.g. `folders/series`; `__root__` for loose root files). */
  folder?: string;
  q?: string;
  status?: WatchStatus;
  favorite?: boolean;
  nsfw?: NsfwFilter;
  parentId?: number;
  topLevel?: boolean;
  includeContainers?: boolean;
  onlyContainers?: boolean;
  sort?: MediaSort;
  order?: SortOrder;
  page?: number;
  pageSize?: number;
}

export interface LibraryFolder {
  folder: string;
  count: number;
}

export interface LibraryFoldersResponse {
  items: LibraryFolder[];
}

export interface ListShortsParams {
  page?: number;
  pageSize?: number;
  nsfw?: NsfwFilter;
  seed?: string | number;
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
type QueryValue = QueryScalar | null | undefined | ReadonlyArray<QueryScalar>;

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
    const response = await fetch(`${API_URL}${path}`, init);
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
    kind: params.kind,
    tag: params.tag,
    folder: params.folder,
    q: params.q,
    status: params.status,
    favorite: params.favorite,
    nsfw: params.nsfw,
    parentId: params.parentId,
    topLevel: params.topLevel,
    includeContainers: params.includeContainers,
    onlyContainers: params.onlyContainers,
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
    kind: params.kind,
    tag: params.tag,
    folder: params.folder,
    q: params.q,
    status: params.status,
    favorite: params.favorite,
    nsfw: params.nsfw,
    sort: params.sort,
    order: params.order,
    page: params.page,
    pageSize: params.pageSize,
  });
  return request<PaginatedMedia>(`/api/library${query}`, options);
}

export function listLibraryFolders(
  params: { nsfw?: NsfwFilter } = {},
  options?: RequestOptions,
): Promise<LibraryFoldersResponse> {
  const query = buildQuery({ nsfw: params.nsfw });
  return request<LibraryFoldersResponse>(`/api/library/folders${query}`, options);
}

export function getLibrary(id: number, options?: RequestOptions): Promise<MediaDetail> {
  return request<MediaDetail>(`/api/library/${id}`, options);
}

export function listLibrarySeasons(id: number, options?: RequestOptions): Promise<SeasonSummary[]> {
  return request<SeasonSummary[]>(`/api/library/${id}/seasons`, options);
}

export function updateMedia(id: number, body: UpdateMediaInput, options?: RequestOptions): Promise<MediaDetail> {
  return request<MediaDetail>(`/api/media/${id}`, { ...options, method: "PATCH", body });
}

export function deleteMedia(id: number, options?: RequestOptions): Promise<DeleteMediaResponse> {
  return request<DeleteMediaResponse>(`/api/media/${id}`, { ...options, method: "DELETE" });
}

export function scan(full = false, options?: RequestOptions): Promise<ScanResult> {
  return request<ScanResult>("/api/scan", { ...options, method: "POST", body: { full } });
}

export function scanStatus(options?: RequestOptions): Promise<ScanStatus> {
  return request<ScanStatus>("/api/scan/status", options);
}

export function listShorts(params: ListShortsParams = {}, options?: RequestOptions): Promise<PaginatedMedia> {
  const query = buildQuery({
    page: params.page,
    pageSize: params.pageSize,
    nsfw: params.nsfw,
    seed: params.seed,
  });
  return request<PaginatedMedia>(`/api/shorts${query}`, options);
}

export function continueWatching(
  params: { limit?: number; nsfw?: NsfwFilter } = {},
  options?: RequestOptions,
): Promise<ContinueWatchingResponse> {
  const query = buildQuery({ limit: params.limit, nsfw: params.nsfw });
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

export function listTags(options?: RequestOptions): Promise<TagList> {
  return request<TagList>("/api/tags", options);
}

/** Resolve a server-relative media URL (poster/backdrop) to an absolute one. */
export function absoluteMediaUrl(url: string | null | undefined): string | null {
  if (!url) {
    return null;
  }
  if (url.startsWith("http://") || url.startsWith("https://")) {
    return url;
  }
  return url.startsWith("/") ? `${API_URL}${url}` : `${API_URL}/${url}`;
}

export function mediaThumbnailUrl(id: number): string {
  return `${API_URL}/api/media/${id}/thumbnail`;
}

export function mediaBannerUrl(id: number): string {
  return `${API_URL}/api/media/${id}/banner`;
}

export function mediaStreamUrl(id: number): string {
  return `${API_URL}/api/media/${id}/stream`;
}
