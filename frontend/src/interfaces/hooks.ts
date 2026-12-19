import type { GestureResponderEvent } from "react-native";
import type { QueryKey } from "@tanstack/react-query";
import type { PaginatedMedia, WatchStatePatch, WatchStatus } from "./api";
import type { SeekSide } from "./player";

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

export interface WatchProgressReporterOptions {
  minIntervalMs?: number;
  minDeltaSecs?: number;
  requirePositivePosition?: boolean;
}

export interface WatchProgressReporter {
  report: (positionSecs: number, durationSecs: number | null | undefined, force?: boolean) => void;
  reset: () => void;
}

export interface UseWatchStateEditorResult {
  status: WatchStatus;
  favorite: boolean;
  pendingAction: string | null;
  isPending: boolean;
  isError: boolean;
  handlePatch: (action: string, body: WatchStatePatch) => void;
}

export interface UseControlsVisibilityResult {
  controlsVisible: boolean;
  setControlsVisible: (visible: boolean) => void;
  clearControlsTimer: () => void;
  scheduleHideControls: () => void;
  showControls: () => void;
  hideControls: () => void;
  toggleControls: () => void;
}

export interface SeekFeedbackState {
  side: SeekSide;
  key: number;
}

export interface UseSeekFeedbackResult {
  seekFeedback: SeekFeedbackState | null;
  flashSeek: (side: SeekSide) => void;
}

export interface UseTapControlsOptions {
  width: number;
  onSeek: (side: SeekSide) => void;
  onTogglePlayback: () => void;
  onToggleControls: () => void;
}

export interface UseTapControlsResult {
  handleSurfacePress: (event: GestureResponderEvent) => void;
}

export interface UseScrubChangeResult {
  isScrubbingRef: { current: boolean };
  setScrubbing: (scrubbing: boolean) => void;
}

export interface PlayerSequenceParams {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
}
