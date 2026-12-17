import { keepPreviousData, useInfiniteQuery, useQuery } from "@tanstack/react-query";
import { useMemo } from "react";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import {
  ApiError,
  continueWatching,
  getLibrary,
  getMedia,
  listLibrary,
  listLibraryContainers,
  listMedia,
  type ContinueWatchingResponse,
} from "@/utils/api";

export const MEDIA_PAGE_SIZE = 40;
export const CONTINUE_WATCHING_LIMIT = 20;

export interface MediaFilters {
  tag?: string;
  onlyContainers?: boolean;
  includeContainers?: boolean;
  q?: string;
  topLevel?: boolean;
}

export function useMediaList(filters: MediaFilters, enabled = true) {
  const { excludedContainerIds, serverUrl } = useAppPreferences();
  const query = useInfiniteQuery({
    queryKey: ["media", serverUrl, filters, excludedContainerIds],
    queryFn: ({ pageParam }) =>
      listMedia({
        ...filters,
        excludeContainerIds: excludedContainerIds,
        page: pageParam,
        pageSize: MEDIA_PAGE_SIZE,
      }),
    enabled,
    initialPageParam: 1,
    getNextPageParam: (lastPage) => (lastPage.hasMore ? lastPage.page + 1 : undefined),
    placeholderData: keepPreviousData,
  });

  const items = useMemo(() => query.data?.pages.flatMap((page) => page.items) ?? [], [query.data]);
  const total = query.data?.pages[0]?.total ?? 0;

  return { ...query, items, total };
}

export interface LibraryFilters {
  tag?: string;
  q?: string;
}

/** Top-level library entities only (posters of movies/series/shorts/videos). */
export function useLibraryList(filters: LibraryFilters, enabled = true) {
  const { excludedContainerIds, serverUrl } = useAppPreferences();
  const query = useInfiniteQuery({
    queryKey: ["library", serverUrl, filters, excludedContainerIds],
    queryFn: ({ pageParam }) =>
      listLibrary({
        ...filters,
        excludeContainerIds: excludedContainerIds,
        page: pageParam,
        pageSize: MEDIA_PAGE_SIZE,
      }),
    enabled,
    initialPageParam: 1,
    getNextPageParam: (lastPage) => (lastPage.hasMore ? lastPage.page + 1 : undefined),
    placeholderData: keepPreviousData,
  });

  const items = useMemo(() => query.data?.pages.flatMap((page) => page.items) ?? [], [query.data]);
  const total = query.data?.pages[0]?.total ?? 0;

  return { ...query, items, total };
}

export function useLibraryContainers() {
  const { serverUrl } = useAppPreferences();
  return useQuery({
    queryKey: ["library", "containers", serverUrl],
    queryFn: () => listLibraryContainers(),
  });
}

export function useContinueWatching() {
  const { excludedContainerIds, serverUrl } = useAppPreferences();
  const query = useQuery({
    queryKey: ["continue-watching", serverUrl, excludedContainerIds],
    queryFn: async (): Promise<ContinueWatchingResponse> => {
      try {
        return await continueWatching({
          limit: CONTINUE_WATCHING_LIMIT,
          excludeContainerIds: excludedContainerIds,
        });
      } catch (error) {
        if (error instanceof ApiError && error.status === 404) {
          return { items: [] };
        }
        throw error;
      }
    },
    retry: false,
  });

  const items = useMemo(() => query.data?.items ?? [], [query.data]);

  return { ...query, items };
}

export function useMediaDetail(id: number | null) {
  const { serverUrl } = useAppPreferences();
  return useQuery({
    queryKey: ["media", "detail", serverUrl, id],
    queryFn: () => {
      if (id === null) {
        throw new ApiError(TEXTS.api.invalidMediaId, "invalid_id", 0);
      }
      return getMedia(id);
    },
    enabled: id !== null,
  });
}

/** Entity detail with seasons grouped (series) — same payload as media detail. */
export function useLibraryDetail(id: number | null) {
  const { serverUrl } = useAppPreferences();
  return useQuery({
    queryKey: ["library", "detail", serverUrl, id],
    queryFn: () => {
      if (id === null) {
        throw new ApiError(TEXTS.api.invalidMediaId, "invalid_id", 0);
      }
      return getLibrary(id);
    },
    enabled: id !== null,
  });
}

