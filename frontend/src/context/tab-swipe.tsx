import { createContext, useContext } from "react";

interface TabSwipeValue {
  setShortsScrubbing: (scrubbing: boolean) => void;
}

export const TabSwipeContext = createContext<TabSwipeValue | null>(null);

export function useTabSwipe(): TabSwipeValue {
  const value = useContext(TabSwipeContext);
  if (value === null) {
    throw new Error("useTabSwipe debe usarse dentro de TabSwipeContext");
  }
  return value;
}
