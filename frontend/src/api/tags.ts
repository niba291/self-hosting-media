import { buildQuery, request } from "@/api/client";
import type { RequestOptions, TagList, TagListParams } from "@/interfaces";

export function listTags(params: TagListParams = {}, options?: RequestOptions): Promise<TagList> {
  const query = buildQuery({
    favorite: params.favorite,
    includeContainers: params.includeContainers,
    onlyContainers: params.onlyContainers,
    excludeContainerIds: params.excludeContainerIds,
  });
  return request<TagList>(`/api/tags${query}`, options);
}
