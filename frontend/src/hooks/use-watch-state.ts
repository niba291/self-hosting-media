import { useMutation, useQueryClient } from "@tanstack/react-query";
import {
  patchWatchState,
  putWatchState,
  type WatchState,
  type WatchStatePatch,
} from "@/utils/api";

export interface PutWatchStateVariables {
  positionSecs: number;
  durationSecs: number;
}

export function usePutWatchState(id: number) {
  return useMutation<WatchState, Error, PutWatchStateVariables>({
    mutationFn: ({ positionSecs, durationSecs }) => putWatchState(id, positionSecs, durationSecs),
    retry: false,
    onError: () => undefined,
  });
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
