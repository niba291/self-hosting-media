import type { QueryKey } from "@tanstack/react-query";
import type { PaginatedMedia } from "./api";

export interface PaginatedMediaQueryOptions {
  queryKey: QueryKey;
  fetchPage: (page: number) => Promise<PaginatedMedia>;
  enabled?: boolean;
}

export interface GridLayoutOptions {
  gap: number;
  padding: number;
  columnsForWidth: (width: number) => number;
}

export interface UseTagsParams {
  favorite?: boolean;
  includeContainers?: boolean;
  onlyContainers?: boolean;
}

export interface MediaFilters {
  tag?: string;
  onlyContainers?: boolean;
  includeContainers?: boolean;
  q?: string;
  favorite?: boolean;
  topLevel?: boolean;
}

export interface LibraryFilters {
  tag?: string;
  q?: string;
}

export interface UseShortsParams {
  seed?: string;
}

export type ReportShortProgress = (
  id: number,
  positionSecs: number,
  durationSecs: number | null | undefined,
) => void;

export interface PutWatchStateVariables {
  positionSecs: number;
  durationSecs: number;
}

export interface PlayerSequenceParams {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
}
