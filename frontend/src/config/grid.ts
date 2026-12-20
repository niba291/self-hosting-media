import type { GridLayoutOptions } from "@/interfaces";

export const POSTER_GRID: GridLayoutOptions = {
  gap: 0,
  padding: 0,
  columnsForWidth: (width) => (width < 500 ? 2 : width < 800 ? 3 : 5),
};

export const LIBRARY_GRID: GridLayoutOptions = {
  gap: 12,
  padding: 16,
  columnsForWidth: (width) => (width < 768 ? 2 : 3),
};
