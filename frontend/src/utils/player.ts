import type {
  MediaSummary,
  ParsedPlayerParams,
  PlayerRouteParams,
  RouteParam,
  WatchState,
  WatchStatus,
} from "@/interfaces";
import { parseMediaId } from "@/utils/media";

function firstValue(value: RouteParam): string | undefined {
  return Array.isArray(value) ? value[0] : value;
}

export function parsePlayerParams(params: PlayerRouteParams): ParsedPlayerParams {
  const rawOrder = firstValue(params.order)?.trim();
  const order = rawOrder === "asc" || rawOrder === "desc" ? rawOrder : undefined;
  return {
    numericId: parseMediaId(params.id),
    source: firstValue(params.source),
    tag: firstValue(params.tag),
    q: firstValue(params.q),
    order,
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
