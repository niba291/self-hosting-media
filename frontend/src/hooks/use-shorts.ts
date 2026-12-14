import { keepPreviousData, useInfiniteQuery } from "@tanstack/react-query";
import { useCallback, useMemo } from "react";
import { listShorts, putWatchState, type NsfwFilter } from "@/utils/api";

export const SHORTS_PAGE_SIZE = 10;

export type ShortsNsfwInput = NsfwFilter | boolean;

export interface UseShortsParams {
  nsfw?: ShortsNsfwInput;
  seed?: string;
}

export type ReportShortProgress = (
  id: number,
  positionSecs: number,
  durationSecs: number | null | undefined,
) => void;

function normalizeNsfw(nsfw: ShortsNsfwInput): NsfwFilter {
  if (typeof nsfw === "boolean") {
    return nsfw ? "include" : "exclude";
  }
  return nsfw;
}

export function useShorts(params: UseShortsParams = {}) {
  const nsfw = normalizeNsfw(params.nsfw ?? "exclude");
  const seed = params.seed;

  const query = useInfiniteQuery({
    queryKey: ["shorts", nsfw, seed ?? ""],
    queryFn: ({ pageParam }) =>
      listShorts({ nsfw, seed, page: pageParam, pageSize: SHORTS_PAGE_SIZE }),
    initialPageParam: 1,
    getNextPageParam: (lastPage) => (lastPage.hasMore ? lastPage.page + 1 : undefined),
    placeholderData: keepPreviousData,
  });

  const items = useMemo(() => query.data?.pages.flatMap((page) => page.items) ?? [], [query.data]);
  const total = query.data?.pages[0]?.total ?? 0;

  return { ...query, items, total };
}

export function useReportShortProgress(): ReportShortProgress {
  return useCallback<ReportShortProgress>((id, positionSecs, durationSecs) => {
    if (!Number.isFinite(id) || id <= 0) {
      return;
    }
    if (!Number.isFinite(positionSecs) || positionSecs < 0) {
      return;
    }
    if (typeof durationSecs !== "number" || !Number.isFinite(durationSecs) || durationSecs <= 0) {
      return;
    }
    void putWatchState(id, positionSecs, durationSecs).catch(() => undefined);
  }, []);
}
