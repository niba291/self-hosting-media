import { useAppPreferences } from "@/context/app-preferences";
import { usePaginatedMediaQuery } from "@/hooks/use-paginated-media";
import { listShorts } from "@/api";
import type { UseShortsParams } from "@/interfaces";

export const SHORTS_PAGE_SIZE = 10;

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
