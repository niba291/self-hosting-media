import type { ReactElement, ReactNode } from "react";
import type { Href } from "expo-router";
import type { StyleProp, ViewStyle } from "react-native";
import type { Edge } from "react-native-safe-area-context";
import type {
  ContinueWatchingItem,
  MediaDetail,
  MediaSummary,
  SeasonSummary,
  SortOrder,
  Tag,
  WatchStatePatch,
  WatchStatus,
} from "./api";
import type { IconName } from "./ui";

export interface PosterGridSkeletonProps {
  columns: number;
  cardWidth: number;
  rows?: number;
}

export interface TagChipsProps {
  tags: Tag[];
  selected: string | undefined;
  onSelect: (name: string | undefined) => void;
}

export interface SortToggleConfig {
  order: SortOrder;
  onToggleOrder: () => void;
}

export interface SearchSortBarProps extends SortToggleConfig {
  placeholder: string;
  search: string;
  onChangeSearch: (value: string) => void;
  tagsActive?: boolean;
  onOpenTags?: () => void;
  tagsA11yLabel?: string;
}

export interface TagFilterDialogProps {
  visible: boolean;
  tags: Tag[];
  selected: string | undefined;
  onSelect: (name: string | undefined) => void;
  onClose: () => void;
}

export interface MediaBrowseHeaderProps {
  title: string;
  children?: ReactNode;
  searchPlaceholder: string;
  searchText: string;
  onChangeSearchText: (value: string) => void;
  tags: Tag[];
  selectedTag: string | undefined;
  onSelectTag: (name: string | undefined) => void;
  listTitle?: string;
}

export interface DetailStateShellProps {
  onBack: () => void;
  children: ReactNode;
}

export interface MediaDetailScreenProps {
  numericId: number | null;
  contentPaddingBottom?: number;
  onBack?: () => void;
  containerHref?: (id: number) => Href;
}

export interface DetailErrorStateProps {
  error: unknown;
  isFetching: boolean;
  onRetry: () => void;
  onBack: () => void;
}

export type DetailContentTab = "containers" | "videos";

export interface DetailContentsProps {
  seasons: SeasonSummary[];
  activeSeason: number | null;
  episodeCount: number;
  showContentTabs: boolean;
  activeContentTab: DetailContentTab;
  activeGroupEmpty: boolean;
  contentSearch: string;
  detailOrder: SortOrder;
  containerRows: MediaSummary[][];
  containerCardWidth: number;
  childVideos: MediaSummary[];
  selectedTag: string | undefined;
  tags: Tag[];
  onSelectTag: (name: string | undefined) => void;
  onSelectSeason: (seasonNumber: number) => void;
  onChangeSearch: (search: string) => void;
  onToggleDetailOrder: () => void;
  onChangeTab: (tab: DetailContentTab) => void;
  onPressItem: (item: MediaSummary) => void;
}

export interface ArtworkImageProps {
  uri: string | null;
  fallbackUri?: string | null;
  title: string;
  available?: boolean;
  fallback?: ReactNode;
  fallbackClassName?: string;
  contentFit?: "cover" | "contain";
  recyclingKey?: string;
  transition?: number;
  showFallback?: boolean;
  className?: string;
  style?: StyleProp<ViewStyle>;
}

export type FadePreset = "poster" | "banner" | "row";

export interface FadeGradientProps {
  preset?: FadePreset;
  start?: string;
  opacity?: number;
  color?: string;
  direction?: "down" | "up";
}

export interface DetailInfoProps {
  detail: MediaDetail;
  saveError: boolean;
  showUnavailable: boolean;
  externalError: string | null;
  onOpenParent: (id: number) => void;
  onOpenRating: () => void;
}

export interface DetailMetadataProps {
  detail: MediaDetail;
  saveError: boolean;
  onOpenParent: (id: number) => void;
}

export interface DetailProgressProps {
  progress: number;
}

export interface DetailSynopsisProps {
  description: string | null;
}

export interface ShortsErrorStateProps {
  description: string;
  onRetry: () => void;
}

export interface MediaActionButtonsProps {
  status: WatchStatus;
  favorite: boolean;
  pendingAction: string | null;
  disabled?: boolean;
  onPatch: (action: string, body: WatchStatePatch) => void;
  layout?: "vertical" | "horizontal";
  variant?: "default" | "overlay";
}

export interface ActionButtonConfig {
  action: string;
  active: boolean;
  label: string;
  icon: IconName;
  color: string;
  overlayColor: string;
  activeClassName: string;
  body: WatchStatePatch;
}

export interface MediaGridLayout {
  columns: number;
  cardWidth: number;
  gap: number;
  paddingHorizontal: number;
}

export interface MediaGridProps {
  items: MediaSummary[];
  layout: MediaGridLayout;
  renderItem: (item: MediaSummary) => ReactElement;
  header?: ReactElement | null;
  empty?: ReactElement | null;
  hasNextPage: boolean | undefined;
  isFetchingNextPage: boolean;
  fetchNextPage: () => unknown;
  onRefresh: () => Promise<unknown>;
}

export interface MediaQuerySummary {
  items: MediaSummary[];
  isLoading: boolean;
  isError: boolean;
  error: unknown;
  hasNextPage: boolean | undefined;
  isFetchingNextPage: boolean;
  fetchNextPage: () => unknown;
  refetch: () => unknown;
}

export interface MediaQueryGridProps {
  query: MediaQuerySummary;
  layout: MediaGridLayout;
  renderItem: (item: MediaSummary) => ReactElement;
  header?: ReactElement | null;
  errorTitle?: string;
  emptyTitle: string;
  emptyDescription: string;
  emptyClassName?: string;
  gridKey?: string;
  hasActiveFilters: boolean;
  onClearFilters: () => void;
  onRefresh: () => Promise<unknown>;
  edges?: Edge[];
}

export interface PosterCardProps {
  item: MediaSummary;
  width: number;
  onPress?: (item: MediaSummary) => void;
  showEpisodeCount?: boolean;
  favorite?: boolean;
}

export interface ContinueWatchingRowProps {
  items: ContinueWatchingItem[];
  onPressItem?: (mediaId: number) => void;
}

export interface ContinueWatchingCardProps {
  item: ContinueWatchingItem;
  onPress?: (mediaId: number) => void;
}

export interface DetailBannerProps {
  bannerUri: string | null;
  fallbackUri: string | null;
  title: string;
  fadeColor: string;
}

export interface DetailHeroProps {
  detail: MediaDetail;
  bannerUri: string | null;
  posterUri: string | null;
  topInset: number;
  status: WatchStatus;
  favorite: boolean;
  pendingAction: string | null;
  saving: boolean;
  playTarget: MediaSummary | null;
  playLabel: string;
  onPatch: (action: string, body: WatchStatePatch) => void;
  onPlay: (item: MediaSummary) => void;
}

export interface SeriesCardProps {
  item: MediaSummary;
  width: number;
  onPress?: (item: MediaSummary) => void;
}

export interface EpisodeRowProps {
  episode: MediaSummary;
  onPress?: (episode: MediaSummary) => void;
}

export interface DetailBackButtonProps {
  onPress: () => void;
}

export interface MediaGridEmptyProps {
  isLoading: boolean;
  isError: boolean;
  error: unknown;
  hasActiveFilters: boolean;
  onRetry: () => void;
  onClearFilters: () => void;
  layout: MediaGridLayout;
  errorTitle?: string;
  emptyTitle: string;
  emptyDescription: string;
  className?: string;
}

export interface EpisodeGroups {
  containers: MediaSummary[];
  videos: MediaSummary[];
}

export interface PlayTarget {
  target: MediaSummary | null;
  label: string;
}

export interface ContainerRow {
  id: number;
  title: string;
  depth: number;
  ancestorHidden: boolean;
}
