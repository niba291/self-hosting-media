import { buildQuery, request, type RequestOptions } from "@/api/client";
import type { TagList, TagListParams } from "@/api/types";

export function listTags(params: TagListParams = {}, options?: RequestOptions): Promise<TagList> {
  const query = buildQuery({
    favorite: params.favorite,
    includeContainers: params.includeContainers,
    onlyContainers: params.onlyContainers,
    excludeContainerIds: params.excludeContainerIds,
  });
  return request<TagList>(`/api/tags${query}`, options);
}
