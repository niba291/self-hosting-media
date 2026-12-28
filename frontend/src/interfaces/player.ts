import type { ComponentRef, ReactNode, RefObject } from "react";
import type { StyleProp, TextStyle, View } from "react-native";
import type { MediaSummary, SortOrder, WatchState, WatchStatePatch, WatchStatus } from "./api";

export interface ShortItemProps {
  item: MediaSummary;
  index: number;
  height: number;
  isActive: boolean;
  isFocused: boolean;
  onEnded?: (index: number) => boolean;
  onScrubChange?: (scrubbing: boolean) => void;
  onPrev?: () => void;
  onNext?: () => void;
  canGoPrev?: boolean;
  canGoNext?: boolean;
  sequenceLength?: number;
}

export interface ShortPlayerProps {
  item: MediaSummary;
  isActive: boolean;
  isFocused: boolean;
  onEnded?: () => boolean;
  onScrubChange?: (scrubbing: boolean) => void;
  onPrev?: () => void;
  onNext?: () => void;
  canGoPrev?: boolean;
  canGoNext?: boolean;
  sequenceLength?: number;
}

export interface SequenceNavButtonsProps {
  canGoPrev?: boolean;
  canGoNext?: boolean;
  onPrev?: () => void;
  onNext?: () => void;
}

export interface PlayerBottomScrimProps {
  height: number;
}

export type TapZone = "left" | "center" | "right";
export type SeekSide = "left" | "right";

export interface PlayerStatusScreenProps {
  title: string;
  description?: string;
  action?: ReactNode;
  loading?: boolean;
  onClose: () => void;
}

export interface PlayerStatusBackScreenProps {
  onClose: () => void;
}

export interface PlayerLoadErrorScreenProps {
  error: unknown;
  isFetching: boolean;
  onRetry: () => void;
  onClose: () => void;
}

export interface PlayerUnavailableScreenProps {
  title: string;
  onClose: () => void;
}

export interface PlayerSequenceHandle {
  setPage: (index: number, animated?: boolean) => void;
}

export interface PlayerSequenceItem {
  id: number;
}

export interface PlayerSequenceProps {
  items: readonly PlayerSequenceItem[];
  initialIndex: number;
  scrollEnabled: boolean;
  onIndexChange: (index: number) => void;
  renderPage: (index: number) => ReactNode;
}

export interface MediaPlayerProps {
  id: number;
  watchState: WatchState;
  knownDurationSecs?: number | null;
  title?: string;
  autoPlay?: boolean;
  muted?: boolean;
  isLandscape?: boolean;
  fullscreenContainerRef?: RefObject<ComponentRef<typeof View> | null>;
  onRotate?: () => void;
  onClose?: () => void;
  overlay?: ReactNode;
  onEnded?: () => boolean;
  onScrubChange?: (scrubbing: boolean) => void;
  onDoubleTap?: () => void;
}

export interface PlayerCenterButtonProps {
  isPlaying: boolean;
  accessibilityLabel: string;
  onPress: () => void;
}

export interface PlayerPosterOverlayProps {
  id: number;
  title?: string;
  showLoading: boolean;
}

export interface PlayerErrorOverlayProps {
  playerError: string;
  isRetrying: boolean;
  onRetry: () => void;
  onClose?: () => void;
}

export interface PlayerTopBarProps {
  title?: string;
  isLandscape: boolean;
  isDesktop: boolean;
  topInset: number;
  leftInset: number;
  rightInset: number;
  scrimHeight: number;
  onClose?: () => void;
  onRotatePress: () => void;
  onFullscreenPress: () => void;
}

export interface PlayerBottomBarProps {
  overlay?: ReactNode;
  scrimHeight: number;
  paddingBottom: number;
  paddingLeft: number;
  paddingRight: number;
  progressPct: number;
  currentTime: number;
  durationSecs: number;
  accessibilityLabel: string;
  onShowControls: () => void;
  onScrubStart: (fraction: number) => void;
  onScrubMove: (fraction: number) => void;
  onScrubEnd: () => void;
  onSeekBy: (deltaSecs: number) => void;
}

export interface ShortPosterBackgroundProps {
  item: MediaSummary;
}

export interface ExpandableOverlayContentProps {
  tags: string[];
  description?: string | null;
  badgeShape?: "rounded" | "pill";
  badgeSize?: "sm" | "md";
  className?: string;
  textClassName?: string;
  textStyle?: StyleProp<TextStyle>;
  onDoubleTap?: () => void;
}

export interface ShortControlsProps {
  item: MediaSummary;
  isPlaying: boolean;
  status: WatchStatus;
  favorite: boolean;
  pendingAction: string | null;
  isPending: boolean;
  isError: boolean;
  progressPct: number;
  positionSecs: number;
  durationSecs: number;
  scrimHeight: number;
  sequenceLength?: number;
  canGoPrev?: boolean;
  canGoNext?: boolean;
  onTogglePlayback: () => void;
  onPatch: (action: string, body: WatchStatePatch) => void;
  onDoubleTap?: () => void;
  onPrev?: () => void;
  onNext?: () => void;
  onShowControls: () => void;
  onScrubStart: (fraction: number) => void;
  onScrubMove: (fraction: number) => void;
  onScrubEnd: () => void;
  onSeekBy: (deltaSecs: number) => void;
}

export interface SeekFeedbackProps {
  side: "left" | "right";
}

export interface MediaProgressBarProps {
  progressPct: number;
  color: string;
  accessibilityLabel: string;
  accessibilityText: string;
  onScrubStart: (fraction: number) => void;
  onScrubMove: (fraction: number) => void;
  onScrubEnd: () => void;
  onSeekBy: (deltaSecs: number) => void;
}

export interface PlayerPageProps {
  item: MediaSummary;
  isActive: boolean;
  showPoster: boolean;
  isFocused: boolean;
  isLandscape: boolean;
  fullscreenContainerRef?: RefObject<ComponentRef<typeof View> | null>;
  sequenceLength: number;
  onEnded: () => boolean;
  onPrev: () => void;
  onNext: () => void;
  onClose: () => void;
  onScrubChange: (scrubbing: boolean) => void;
  onRotate: () => void;
}

export type RouteParam = string | string[] | undefined;

export interface PlayerRouteParams {
  id: RouteParam;
  source?: RouteParam;
  tag?: RouteParam;
  q?: RouteParam;
  order?: RouteParam;
}

export interface ParsedPlayerParams {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
  order?: SortOrder;
}

export type PlayerSource = "home" | "favorites" | "continue";

export interface PlayerContext {
  source?: PlayerSource;
  tag?: string;
  q?: string;
  order?: SortOrder;
}
