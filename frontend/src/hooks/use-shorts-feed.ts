import { useIsFocused } from "expo-router";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { FlatList, Platform, useWindowDimensions, type LayoutChangeEvent } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useShorts } from "@/hooks/use-shorts";
import { TEXTS } from "@/config/texts";
import { useTabSwipe } from "@/context/tab-swipe";
import { ApiError } from "@/api";
import type {
  MediaSummary,
  ShortsItemLayout,
  ShortsViewTokenInfo,
  UseShortsFeedOptions,
  UseShortsFeedResult,
} from "@/interfaces";

const SHORTS_NAV_OFFSET = 84;

export function shortsNavOffset(bottomInset: number): number {
  if (Platform.OS === "web") {
    return 0;
  }
  return SHORTS_NAV_OFFSET + bottomInset;
}

function newShuffleSeed(): string {
  return Math.random().toString(36).slice(2) + Date.now().toString(36);
}

function resolveErrorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    return error.status === 404 ? TEXTS.shorts.feedNotAvailable : error.message;
  }
  return TEXTS.common.backendUnavailable;
}

export function useShortsFeed({ shuffle }: UseShortsFeedOptions): UseShortsFeedResult {
  const { height: windowHeight } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const isFocused = useIsFocused();
  const listRef = useRef<FlatList<MediaSummary>>(null);
  const activeIndexRef = useRef(0);
  const pageHeightRef = useRef(windowHeight);
  const resizeIndexRef = useRef<number | null>(null);

  const [pageHeight, setPageHeight] = useState(windowHeight);
  const [activeIndex, setActiveIndex] = useState(0);
  const [isScrubbing, setIsScrubbing] = useState(false);
  const { setShortsScrubbing } = useTabSwipe();
  const [shuffleSeed] = useState(() => newShuffleSeed());
  const {
    items,
    isLoading,
    isError,
    error,
    isFetchingNextPage,
    isFetchNextPageError,
    hasNextPage,
    fetchNextPage,
    refetch: refetchQuery,
  } = useShorts({ seed: shuffle ? shuffleSeed : undefined });

  const currentIndex = items.length > 0 ? Math.min(activeIndex, items.length - 1) : activeIndex;

  useEffect(() => {
    pageHeightRef.current = pageHeight;
  }, [pageHeight]);

  useEffect(() => {
    const targetIndex = resizeIndexRef.current;
    if (targetIndex === null) {
      return;
    }
    resizeIndexRef.current = null;
    const list = listRef.current;
    if (!list || pageHeight <= 0) {
      return;
    }
    list.scrollToOffset({ offset: pageHeight * targetIndex, animated: false });
  }, [pageHeight]);

  useEffect(() => {
    if (
      isFocused &&
      hasNextPage &&
      !isFetchingNextPage &&
      items.length > 0 &&
      currentIndex >= items.length - 3
    ) {
      void fetchNextPage();
    }
  }, [currentIndex, items.length, isFocused, hasNextPage, isFetchingNextPage, fetchNextPage]);

  const setScrubbing = useCallback(
    (scrubbing: boolean) => {
      setIsScrubbing(scrubbing);
      setShortsScrubbing(scrubbing);
    },
    [setShortsScrubbing],
  );

  useEffect(
    () => () => {
      setShortsScrubbing(false);
    },
    [setShortsScrubbing],
  );

  const handleLayout = useCallback(
    (event: LayoutChangeEvent) => {
      const availableHeight = event.nativeEvent.layout.height - shortsNavOffset(insets.bottom);
      if (availableHeight > 0 && Math.abs(availableHeight - pageHeightRef.current) > 1) {
        pageHeightRef.current = availableHeight;
        resizeIndexRef.current = Math.min(
          activeIndexRef.current,
          Math.max(items.length - 1, 0),
        );
        setPageHeight(availableHeight);
      }
    },
    [insets.bottom, items.length],
  );

  const handleLoadMore = useCallback(() => {
    if (hasNextPage && !isFetchingNextPage) {
      void fetchNextPage();
    }
  }, [fetchNextPage, hasNextPage, isFetchingNextPage]);

  const refetch = useCallback(() => {
    void refetchQuery();
  }, [refetchQuery]);

  const handleShortEnded = useCallback(
    (index: number) => {
      if (index + 1 >= items.length) {
        return false;
      }
      listRef.current?.scrollToIndex({ index: index + 1, animated: true });
      return true;
    },
    [items.length],
  );

  const goToIndex = useCallback(
    (index: number) => {
      if (index < 0 || index >= items.length) {
        return;
      }
      listRef.current?.scrollToIndex({ index, animated: true });
    },
    [items.length],
  );

  const onViewableItemsChanged = useCallback((info: ShortsViewTokenInfo) => {
    const visible = info.viewableItems.find(
      (viewToken) => viewToken.isViewable && typeof viewToken.index === "number",
    );
    const nextIndex = visible?.index;
    if (typeof nextIndex === "number" && nextIndex !== activeIndexRef.current) {
      activeIndexRef.current = nextIndex;
      setActiveIndex(nextIndex);
    }
  }, []);

  const viewabilityConfig = useMemo(() => ({ itemVisiblePercentThreshold: 80 }), []);

  const getItemLayout = useCallback(
    (_data: ArrayLike<MediaSummary> | null | undefined, index: number): ShortsItemLayout => ({
      length: pageHeight,
      offset: pageHeight * index,
      index,
    }),
    [pageHeight],
  );

  return {
    listRef,
    items,
    currentIndex,
    pageHeight,
    isFocused,
    isScrubbing,
    isLoading,
    isError,
    errorMessage: resolveErrorMessage(error),
    isFetchingNextPage,
    canRetryNextPage: isFetchNextPageError && hasNextPage,
    refetch,
    setScrubbing,
    handleLayout,
    handleLoadMore,
    handleShortEnded,
    goToIndex,
    onViewableItemsChanged,
    viewabilityConfig,
    getItemLayout,
  };
}
