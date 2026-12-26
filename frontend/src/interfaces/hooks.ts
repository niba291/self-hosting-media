import type { VideoPlayer, VideoPlayerStatus } from "expo-video";
import type { RefObject } from "react";
import type {
  FlatList,
  GestureResponderEvent,
  LayoutChangeEvent,
} from "react-native";
import type { QueryKey } from "@tanstack/react-query";
import type {
  MediaSort,
  MediaSummary,
  PaginatedMedia,
  SortOrder,
  Tag,
  WatchState,
  WatchStatePatch,
  WatchStatus,
} from "./api";
import type { MediaGridLayout } from "./media";
import type { ViewableToken } from "./app";
import type { PlayerSource, SeekSide } from "./player";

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

export interface UseGridLayoutResult {
  width: number;
  layout: MediaGridLayout;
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
  sort?: MediaSort;
  order?: SortOrder;
}

export interface LibraryFilters {
  tag?: string;
  q?: string;
  sort?: MediaSort;
  order?: SortOrder;
}

export interface UseSortOrderResult {
  order: SortOrder;
  toggleOrder: () => void;
}

export interface UseShortsParams {
  seed?: string;
}

export interface UseShortsFeedOptions {
  shuffle: boolean;
}

export interface ShortsViewTokenInfo {
  viewableItems: ViewableToken[];
  changed: ViewableToken[];
}

export interface ShortsItemLayout {
  length: number;
  offset: number;
  index: number;
}

export interface UseShortsFeedResult {
  listRef: RefObject<FlatList<MediaSummary> | null>;
  items: MediaSummary[];
  currentIndex: number;
  pageHeight: number;
  isFocused: boolean;
  isScrubbing: boolean;
  isLoading: boolean;
  isError: boolean;
  errorMessage: string;
  isFetchingNextPage: boolean;
  canRetryNextPage: boolean;
  refetch: () => void;
  setScrubbing: (scrubbing: boolean) => void;
  handleLayout: (event: LayoutChangeEvent) => void;
  handleLoadMore: () => void;
  handleShortEnded: (index: number) => boolean;
  goToIndex: (index: number) => void;
  onViewableItemsChanged: (info: ShortsViewTokenInfo) => void;
  viewabilityConfig: { itemVisiblePercentThreshold: number };
  getItemLayout: (
    data: ArrayLike<MediaSummary> | null | undefined,
    index: number,
  ) => ShortsItemLayout;
}

export interface UsePlayerViewportResult {
  isLandscape: boolean;
  handleManualRotate: () => void;
}

export interface UseMediaBrowseOptions {
  source?: PlayerSource;
  order?: SortOrder;
  tagsParams?: UseTagsParams;
}

export interface UseMediaBrowseResult {
  tag: string | undefined;
  setTag: (tag: string | undefined) => void;
  searchText: string;
  setSearchText: (value: string) => void;
  debouncedQuery: string;
  hasQuery: boolean;
  hasActiveFilters: boolean;
  tagsQuery: {
    items: Tag[];
    refetch: () => Promise<unknown>;
  };
  clearFilters: () => void;
  openMedia: (item: MediaSummary) => void;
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
  toggleControls: () => void;
}

interface SeekFeedbackState {
  side: SeekSide;
  key: number;
}

export interface UseSeekFeedbackResult {
  seekFeedback: SeekFeedbackState | null;
  flashSeek: (side: SeekSide) => void;
}

export interface UseFavoriteFeedbackResult {
  favoriteFeedbackKey: number | null;
  flashFavorite: () => void;
}

export interface UseTapControlsOptions {
  width: number;
  onSeek: (side: SeekSide) => void;
  onDoubleTap: () => void;
  onToggleControls: () => void;
}

export interface UseTapControlsResult {
  handleSurfacePress: (event: GestureResponderEvent) => void;
}

export interface UseScrubChangeResult {
  isScrubbingRef: { current: boolean };
  setScrubbing: (scrubbing: boolean) => void;
}

export interface UseMediaPlayerOptions {
  id: number;
  watchState: WatchState;
  knownDurationSecs?: number | null;
  autoPlay?: boolean;
  muted?: boolean;
  playerWidth: number;
  onEnded?: () => boolean;
  onScrubChange?: (scrubbing: boolean) => void;
  onDoubleTap?: () => void;
}

export interface UseMediaPlayerResult {
  player: VideoPlayer;
  playerStatus: VideoPlayerStatus;
  playerError: string | null;
  firstFrameRendered: boolean;
  handleFirstFrameRendered: () => void;
  isRetrying: boolean;
  isPlaying: boolean;
  currentTime: number;
  durationSecs: number;
  controlsVisible: boolean;
  seekFeedback: SeekFeedbackState | null;
  favoriteFeedbackKey: number | null;
  showControls: () => void;
  togglePlayback: () => void;
  seekBy: (seconds: number, side: SeekSide) => void;
  handleSurfacePress: (event: GestureResponderEvent) => void;
  seekToFraction: (fraction: number) => void;
  handleScrubStart: (fraction: number) => void;
  handleScrubEnd: () => void;
  handleRetry: () => Promise<void>;
}

export interface PlayerSequenceParams {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
  order?: SortOrder;
}
