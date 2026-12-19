import { buildQuery, request, type RequestOptions } from "@/api/client";
import type {
  ListMediaParams,
  LibraryContainersResponse,
  MediaDetail,
  PaginatedMedia,
} from "@/api/types";

export type ListLibraryParams = Omit<ListMediaParams, "topLevel" | "parentId" | "includeContainers">;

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
