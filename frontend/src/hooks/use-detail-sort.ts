import { useSort } from "@/hooks/use-sort";
import type { DetailSort, SortOrder, UseDetailSortResult } from "@/interfaces";

export const DEFAULT_DETAIL_SORT: DetailSort = "episode";
export const DEFAULT_DETAIL_ORDER: SortOrder = "asc";

const SORT_DEFAULT_ORDER: Record<DetailSort, SortOrder> = {
  episode: "asc",
  title: "asc",
  year: "desc",
};

export function useDetailSort(): UseDetailSortResult {
  return useSort<DetailSort>({
    defaultSort: DEFAULT_DETAIL_SORT,
    defaultOrder: DEFAULT_DETAIL_ORDER,
    defaultOrderBySort: SORT_DEFAULT_ORDER,
  });
}
