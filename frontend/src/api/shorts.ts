import { buildQuery, request } from "@/api/client";
import type { ListShortsParams, PaginatedMedia, RequestOptions } from "@/interfaces";

export function listShorts(params: ListShortsParams = {}, options?: RequestOptions): Promise<PaginatedMedia> {
  const query = buildQuery({
    page: params.page,
    pageSize: params.pageSize,
    seed: params.seed,
    excludeContainerIds: params.excludeContainerIds,
  });
  return request<PaginatedMedia>(`/api/shorts${query}`, options);
}
