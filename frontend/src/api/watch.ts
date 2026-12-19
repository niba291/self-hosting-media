import { buildQuery, request, type RequestOptions } from "@/api/client";
import type {
  ContinueWatchingParams,
  ContinueWatchingResponse,
  WatchState,
  WatchStatePatch,
} from "@/api/types";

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
