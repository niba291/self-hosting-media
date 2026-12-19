import { TEXTS } from "@/config/texts";
import type { DetailSort, MediaSort, SortOption } from "@/interfaces";

export const LIBRARY_SORT_OPTIONS: SortOption<MediaSort>[] = [
  { value: "added", label: TEXTS.sort.fields.added },
  { value: "title", label: TEXTS.sort.fields.title },
  { value: "year", label: TEXTS.sort.fields.year },
  { value: "lastWatched", label: TEXTS.sort.fields.lastWatched },
];

export const DETAIL_SORT_OPTIONS: SortOption<DetailSort>[] = [
  { value: "episode", label: TEXTS.sort.fields.episode },
  { value: "title", label: TEXTS.sort.fields.title },
  { value: "year", label: TEXTS.sort.fields.year },
];
