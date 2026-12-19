import { useCallback, useState } from "react";
import type { SortOrder, UseSortOrderResult } from "@/interfaces";

export function useSortOrder(defaultOrder: SortOrder): UseSortOrderResult {
  const [order, setOrder] = useState<SortOrder>(defaultOrder);

  const toggleOrder = useCallback(() => {
    setOrder((current) => (current === "asc" ? "desc" : "asc"));
  }, []);

  return { order, toggleOrder };
}
