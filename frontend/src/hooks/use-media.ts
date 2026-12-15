import { keepPreviousData, useInfiniteQuery, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useMemo } from "react";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import {
  ApiError,
  continueWatching,
  getLibrary,
  getMedia,
  listLibrary,
  listLibraryFolders,
  listMedia,
  scan,
  type ContinueWatchingResponse,
  type MediaKind,
  type NsfwFilter,
} from "@/utils/api";

export const MEDIA_PAGE_SIZE = 40;
export const CONTINUE_WATCHING_LIMIT = 20;

export interface MediaFilters {
  kind?: MediaKind;
  tag?: string;
  onlyContainers?: boolean;
  includeContainers?: boolean;
  q?: string;
  nsfw: NsfwFilter;
  topLevel?: boolean;
}

export function useMediaList(filters: MediaFilters, enabled = true) {
  const query = useInfiniteQuery({
    queryKey: ["media", filters],
    queryFn: ({ pageParam }) => listMedia({ ...filters, page: pageParam, pageSize: MEDIA_PAGE_SIZE }),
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
  kind?: MediaKind;
  tag?: string;
  folder?: string;
  q?: string;
  nsfw: NsfwFilter;
}

/** Distinct folder categories in the library (for the folder filter chips). */
export function useLibraryFolders(nsfw: NsfwFilter) {
  const query = useQuery({
    queryKey: ["library", "folders", nsfw],
    queryFn: () => listLibraryFolders({ nsfw }),
  });

  const items = useMemo(() => query.data?.items ?? [], [query.data]);

  return { ...query, items };
}

/** Top-level library entities only (posters of movies/series/shorts/videos). */
export function useLibraryList(filters: LibraryFilters, enabled = true) {
  const query = useInfiniteQuery({
    queryKey: ["library", filters],
    queryFn: ({ pageParam }) => listLibrary({ ...filters, page: pageParam, pageSize: MEDIA_PAGE_SIZE }),
    enabled,
    initialPageParam: 1,
    getNextPageParam: (lastPage) => (lastPage.hasMore ? lastPage.page + 1 : undefined),
    placeholderData: keepPreviousData,
  });

  const items = useMemo(() => query.data?.pages.flatMap((page) => page.items) ?? [], [query.data]);
  const total = query.data?.pages[0]?.total ?? 0;

  return { ...query, items, total };
}

export function useContinueWatching() {
  const { showNsfw } = useAppPreferences();
  const query = useQuery({
    queryKey: ["continue-watching", showNsfw],
    queryFn: async (): Promise<ContinueWatchingResponse> => {
      try {
        return await continueWatching({
          limit: CONTINUE_WATCHING_LIMIT,
          nsfw: showNsfw ? "include" : "exclude",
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
  return useQuery({
    queryKey: ["media", "detail", id],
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
  return useQuery({
    queryKey: ["library", "detail", id],
    queryFn: () => {
      if (id === null) {
        throw new ApiError(TEXTS.api.invalidMediaId, "invalid_id", 0);
      }
      return getLibrary(id);
    },
    enabled: id !== null,
  });
}

export function useScan() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (full: boolean) => scan(full, { timeoutMs: 600_000 }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["media"] });
      void queryClient.invalidateQueries({ queryKey: ["library"] });
      void queryClient.invalidateQueries({ queryKey: ["tags"] });
      void queryClient.invalidateQueries({ queryKey: ["continue-watching"] });
    },
  });
}
