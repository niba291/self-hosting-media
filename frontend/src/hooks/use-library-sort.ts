import { useCallback, useState } from "react";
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
  const [sort, setSortState] = useState<MediaSort>(DEFAULT_LIBRARY_SORT);
  const [order, setOrder] = useState<SortOrder>(DEFAULT_LIBRARY_ORDER);

  const setSort = useCallback((next: MediaSort) => {
    setSortState(next);
    setOrder(SORT_DEFAULT_ORDER[next]);
  }, []);

  const toggleOrder = useCallback(() => {
    setOrder((current) => (current === "asc" ? "desc" : "asc"));
  }, []);

  return { sort, order, setSort, toggleOrder };
}
