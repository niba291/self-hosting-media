import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";
import { patchWatchState, putWatchState } from "@/api";
import { enqueueWatchProgress } from "@/utils/watch-progress";
import type {
  MediaSummary,
  UseWatchStateEditorResult,
  WatchProgressReporter,
  WatchProgressReporterOptions,
  WatchState,
  WatchStatePatch,
  WatchStatus,
} from "@/interfaces";
import { isPositiveFinite } from "@/utils/number";

export function useWatchProgressReporter(
  id: number,
  {
    minIntervalMs = 0,
    minDeltaSecs = 0,
    requirePositivePosition = false,
  }: WatchProgressReporterOptions = {},
): WatchProgressReporter {
  const lastReportAtRef = useRef(0);
  const lastReportedRef = useRef<{ positionSecs: number; durationSecs: number } | null>(null);

  const report = useCallback(
    (positionSecs: number, durationSecs: number | null | undefined, force = false) => {
      if (requirePositivePosition) {
        if (!(typeof positionSecs === "number" && Number.isFinite(positionSecs) && positionSecs > 0)) {
          return;
        }
      } else if (!Number.isFinite(positionSecs) || positionSecs < 0) {
        return;
      }
      if (!isPositiveFinite(durationSecs)) {
        return;
      }
      const now = Date.now();
      if (!force && minIntervalMs > 0 && now - lastReportAtRef.current < minIntervalMs) {
        return;
      }
      const last = lastReportedRef.current;
      if (
        last &&
        Math.abs(positionSecs - last.positionSecs) < minDeltaSecs &&
        Math.abs(durationSecs - last.durationSecs) < minDeltaSecs
      ) {
        return;
      }
      lastReportAtRef.current = now;
      lastReportedRef.current = { positionSecs, durationSecs };
      enqueueWatchProgress(id, positionSecs, durationSecs, putWatchState);
    },
    [id, minDeltaSecs, minIntervalMs, requirePositivePosition],
  );

  const reset = useCallback(() => {
    lastReportedRef.current = null;
  }, []);

  return { report, reset };
}

export function usePatchWatchState(id: number) {
  const queryClient = useQueryClient();

  return useMutation<WatchState, Error, WatchStatePatch>({
    mutationFn: (body) => patchWatchState(id, body),
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ["media"] }),
        queryClient.invalidateQueries({ queryKey: ["library"] }),
        queryClient.invalidateQueries({ queryKey: ["continue-watching"] }),
        queryClient.invalidateQueries({ queryKey: ["shorts"] }),
        queryClient.invalidateQueries({ queryKey: ["tags"] }),
      ]);
    },
  });
}

export function useWatchStateEditor(item: MediaSummary): UseWatchStateEditorResult {
  const patchMutation = usePatchWatchState(item.id);
  const [pendingAction, setPendingAction] = useState<string | null>(null);
  const [statusOverride, setStatusOverride] = useState<{
    watchStatus: WatchStatus;
    value: WatchStatus;
  } | null>(null);
  const [favoriteOverride, setFavoriteOverride] = useState<{
    favorite: boolean;
    value: boolean;
  } | null>(null);

  const baseFavorite = Boolean(item.favorite);
  const status =
    statusOverride && statusOverride.watchStatus === item.watchStatus
      ? statusOverride.value
      : item.watchStatus;
  const favorite =
    favoriteOverride && favoriteOverride.favorite === baseFavorite
      ? favoriteOverride.value
      : baseFavorite;

  const handlePatch = useCallback(
    (action: string, body: WatchStatePatch) => {
      setPendingAction(action);
      if (body.status !== undefined) {
        setStatusOverride({ watchStatus: item.watchStatus, value: body.status });
      }
      if (body.favorite !== undefined) {
        setFavoriteOverride({ favorite: baseFavorite, value: body.favorite });
      }
      patchMutation.mutate(body, {
        onError: () => {
          setStatusOverride(null);
          setFavoriteOverride(null);
        },
        onSettled: () => setPendingAction(null),
      });
    },
    [baseFavorite, item.watchStatus, patchMutation],
  );

  return {
    status,
    favorite,
    pendingAction,
    isPending: patchMutation.isPending,
    isError: patchMutation.isError,
    handlePatch,
  };
}
