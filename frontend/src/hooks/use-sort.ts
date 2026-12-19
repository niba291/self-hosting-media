import { useCallback, useState } from "react";
import type { SortOrder, UseSortConfig, UseSortResult } from "@/interfaces";

export function useSort<T extends string>({
  defaultSort,
  defaultOrder,
  defaultOrderBySort,
}: UseSortConfig<T>): UseSortResult<T> {
  const [sort, setSortState] = useState<T>(defaultSort);
  const [order, setOrder] = useState<SortOrder>(defaultOrder);

  const setSort = useCallback(
    (next: T) => {
      setSortState(next);
      setOrder(defaultOrderBySort[next]);
    },
    [defaultOrderBySort],
  );

  const toggleOrder = useCallback(() => {
    setOrder((current) => (current === "asc" ? "desc" : "asc"));
  }, []);

  return { sort, order, setSort, toggleOrder };
}
