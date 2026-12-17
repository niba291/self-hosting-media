import { useCallback } from "react";
import { useAppPreferences } from "@/context/app-preferences";
import { usePaginatedMediaQuery } from "@/hooks/use-paginated-media";
import { listShorts, putWatchState } from "@/utils/api";

export const SHORTS_PAGE_SIZE = 10;

export interface UseShortsParams {
  seed?: string;
}

export type ReportShortProgress = (
  id: number,
  positionSecs: number,
  durationSecs: number | null | undefined,
) => void;

export function useShorts(params: UseShortsParams = {}) {
  const seed = params.seed;
  const { excludedContainerIds, serverUrl } = useAppPreferences();

  return usePaginatedMediaQuery({
    queryKey: ["shorts", serverUrl, seed ?? "", excludedContainerIds],
    fetchPage: (page) =>
      listShorts({
        seed,
        excludeContainerIds: excludedContainerIds,
        page,
        pageSize: SHORTS_PAGE_SIZE,
      }),
  });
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
