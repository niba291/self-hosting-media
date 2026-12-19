import type { MediaSummary, WatchState, WatchStatus } from "@/api";
import { parseMediaId } from "@/utils/media";

type RouteParam = string | string[] | undefined;

export interface PlayerRouteParams {
  id: RouteParam;
  source?: RouteParam;
  tag?: RouteParam;
  q?: RouteParam;
}

export interface ParsedPlayerParams {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
}

function firstValue(value: RouteParam): string | undefined {
  return Array.isArray(value) ? value[0] : value;
}

export function parsePlayerParams(params: PlayerRouteParams): ParsedPlayerParams {
  return {
    numericId: parseMediaId(params.id),
    source: firstValue(params.source),
    tag: firstValue(params.tag),
    q: firstValue(params.q),
  };
}

export function buildWatchState(
  item: MediaSummary,
  status: WatchStatus,
  favorite: boolean,
): WatchState {
  return {
    status,
    positionSecs: item.durationSecs && item.progressPct > 0 ? item.durationSecs * (item.progressPct / 100) : 0,
    durationSecs: item.durationSecs,
    favorite,
    updatedAt: "",
  };
}
