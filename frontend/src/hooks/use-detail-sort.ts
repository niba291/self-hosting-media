import { useCallback, useState } from "react";
import type { DetailSort, SortOrder, UseDetailSortResult } from "@/interfaces";

export const DEFAULT_DETAIL_SORT: DetailSort = "episode";
export const DEFAULT_DETAIL_ORDER: SortOrder = "asc";

const SORT_DEFAULT_ORDER: Record<DetailSort, SortOrder> = {
  episode: "asc",
  title: "asc",
  year: "desc",
};

export function useDetailSort(): UseDetailSortResult {
  const [sort, setSortState] = useState<DetailSort>(DEFAULT_DETAIL_SORT);
  const [order, setOrder] = useState<SortOrder>(DEFAULT_DETAIL_ORDER);

  const setSort = useCallback((next: DetailSort) => {
    setSortState(next);
    setOrder(SORT_DEFAULT_ORDER[next]);
  }, []);

  const toggleOrder = useCallback(() => {
    setOrder((current) => (current === "asc" ? "desc" : "asc"));
  }, []);

  return { sort, order, setSort, toggleOrder };
}
