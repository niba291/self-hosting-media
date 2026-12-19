import { buildQuery, request, type RequestOptions } from "@/api/client";
import type { ListShortsParams, PaginatedMedia } from "@/api/types";

export function listShorts(params: ListShortsParams = {}, options?: RequestOptions): Promise<PaginatedMedia> {
  const query = buildQuery({
    page: params.page,
    pageSize: params.pageSize,
    seed: params.seed,
    excludeContainerIds: params.excludeContainerIds,
  });
  return request<PaginatedMedia>(`/api/shorts${query}`, options);
}
