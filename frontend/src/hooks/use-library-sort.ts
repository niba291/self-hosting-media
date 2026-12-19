import { useSort } from "@/hooks/use-sort";
import type { MediaSort, SortOrder, UseLibrarySortResult } from "@/interfaces";

export const DEFAULT_LIBRARY_SORT: MediaSort = "added";
export const DEFAULT_LIBRARY_ORDER: SortOrder = "desc";

const SORT_DEFAULT_ORDER: Record<MediaSort, SortOrder> = {
  added: "desc",
  title: "asc",
  year: "desc",
  lastWatched: "desc",
};

export function useLibrarySort(): UseLibrarySortResult {
  return useSort<MediaSort>({
    defaultSort: DEFAULT_LIBRARY_SORT,
    defaultOrder: DEFAULT_LIBRARY_ORDER,
    defaultOrderBySort: SORT_DEFAULT_ORDER,
  });
}
