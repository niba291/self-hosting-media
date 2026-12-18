import { useIsFocused } from "expo-router";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  ActivityIndicator,
  FlatList,
  Pressable,
  Text,
  useWindowDimensions,
  View,
  type LayoutChangeEvent,
} from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { ShortItem } from "@/components/player/short-item";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { Loading } from "@/components/ui/loading";
import { useReportShortProgress, useShorts } from "@/hooks/use-shorts";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { useTabSwipe } from "@/context/tab-swipe";
import { ApiError, type MediaSummary } from "@/utils/api";

interface ViewableToken {
  index: number | null | undefined;
  isViewable: boolean;
}

const SHORTS_NAV_OFFSET = 84;

function newShuffleSeed(): string {
  return Math.random().toString(36).slice(2) + Date.now().toString(36);
}

export default function ShortsScreen() {
  const { height: windowHeight } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const isFocused = useIsFocused();
  const listRef = useRef<FlatList<MediaSummary>>(null);
  const activeIndexRef = useRef(0);
  const pageHeightRef = useRef(windowHeight);

  const [pageHeight, setPageHeight] = useState(windowHeight);
  const [activeIndex, setActiveIndex] = useState(0);
  const [isScrubbing, setIsScrubbing] = useState(false);
  const { setShortsScrubbing } = useTabSwipe();
  const { shuffleShorts } = useAppPreferences();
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
    refetch,
  } = useShorts({ seed: shuffleShorts ? shuffleSeed : undefined });

  const reportProgress = useReportShortProgress();
  const currentIndex = items.length > 0 ? Math.min(activeIndex, items.length - 1) : activeIndex;

  useEffect(() => {
    pageHeightRef.current = pageHeight;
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

  const handleScrubChange = useCallback(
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
      const availableHeight = event.nativeEvent.layout.height - (SHORTS_NAV_OFFSET + insets.bottom);
      if (availableHeight > 0 && Math.abs(availableHeight - pageHeightRef.current) > 1) {
        pageHeightRef.current = availableHeight;
        setPageHeight(availableHeight);
      }
    },
    [insets.bottom],
  );

  const handleEndReached = useCallback(() => {
    if (hasNextPage && !isFetchingNextPage) {
      void fetchNextPage();
    }
  }, [fetchNextPage, hasNextPage, isFetchingNextPage]);

  const handleRetryNextPage = useCallback(() => {
    if (hasNextPage && !isFetchingNextPage) {
      void fetchNextPage();
    }
  }, [fetchNextPage, hasNextPage, isFetchingNextPage]);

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

  const onViewableItemsChanged = useCallback(
    (info: { viewableItems: ViewableToken[]; changed: ViewableToken[] }) => {
      const visible = info.viewableItems.find(
        (viewToken) => viewToken.isViewable && typeof viewToken.index === "number",
      );
      const nextIndex = visible?.index;
      if (typeof nextIndex === "number" && nextIndex !== activeIndexRef.current) {
        activeIndexRef.current = nextIndex;
        setActiveIndex(nextIndex);
      }
    },
    [],
  );

  const viewabilityConfig = useMemo(() => ({ itemVisiblePercentThreshold: 80 }), []);

  const getItemLayout = useCallback(
    (_data: ArrayLike<MediaSummary> | null | undefined, index: number) => ({
      length: pageHeight,
      offset: pageHeight * index,
      index,
    }),
    [pageHeight],
  );

  const renderItem = useCallback(
    ({ item, index }: { item: MediaSummary; index: number }) => (
      <ShortItem
        item={item}
        index={index}
        height={pageHeight}
        isActive={index === currentIndex}
        isFocused={isFocused}
        onReportProgress={reportProgress}
        onEnded={handleShortEnded}
        onScrubChange={handleScrubChange}
        onPrev={currentIndex > 0 ? () => goToIndex(currentIndex - 1) : undefined}
        onNext={currentIndex < items.length - 1 ? () => goToIndex(currentIndex + 1) : undefined}
        canGoPrev={currentIndex > 0}
        canGoNext={currentIndex < items.length - 1}
        sequenceLength={items.length}
      />
    ),
    [currentIndex, goToIndex, handleScrubChange, handleShortEnded, isFocused, items.length, pageHeight, reportProgress],
  );

  const keyExtractor = useCallback((item: MediaSummary) => String(item.id), []);

  const errorMessage =
    error instanceof ApiError
      ? error.status === 404
        ? TEXTS.shorts.feedNotAvailable
        : error.message
      : TEXTS.common.backendUnavailable;

  let content: React.ReactNode;
  if (items.length > 0) {
    content = (
      <FlatList
        ref={listRef}
        data={items}
        keyExtractor={keyExtractor}
        renderItem={renderItem}
        getItemLayout={getItemLayout}
        style={{ flex: 1 }}
        pagingEnabled
        scrollEnabled={!isScrubbing}
        decelerationRate="fast"
        showsVerticalScrollIndicator={false}
        onViewableItemsChanged={onViewableItemsChanged}
        viewabilityConfig={viewabilityConfig}
        onEndReached={handleEndReached}
        onEndReachedThreshold={0.5}
        windowSize={3}
        initialNumToRender={3}
        maxToRenderPerBatch={3}
        removeClippedSubviews={false}
      />
    );
  } else if (isLoading) {
    content = <Loading message={TEXTS.shorts.loading} />;
  } else if (isError) {
    content = (
      <View className="flex-1 items-center justify-center px-4">
        <EmptyState
          title={TEXTS.shorts.loadErrorTitle}
          description={errorMessage}
          action={
            <Button
              onPress={() => {
                void refetch();
              }}
            >
              {TEXTS.common.retry}
            </Button>
          }
        />
      </View>
    );
  } else {
    content = (
      <View className="flex-1 items-center justify-center px-4">
        <EmptyState
          title={TEXTS.shorts.emptyTitle}
          description={TEXTS.shorts.emptyDescription}
          action={
            <Button
              variant="secondary"
              onPress={() => {
                void refetch();
              }}
            >
              {TEXTS.shorts.update}
            </Button>
          }
        />
      </View>
    );
  }

  return (
    <View
      className="flex-1 bg-black"
      style={{ paddingBottom: SHORTS_NAV_OFFSET + insets.bottom }}
      onLayout={handleLayout}
    >
    {content}
    {isFetchingNextPage ? (
      <View className="absolute bottom-6 left-0 right-0 items-center" pointerEvents="none">
        <ActivityIndicator color="#ffffff" />
      </View>
    ) : null}
    {isFetchNextPageError && hasNextPage ? (
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.shorts.retryMoreA11y}
        onPress={handleRetryNextPage}
        className="absolute bottom-6 self-center rounded-full bg-neutral-950/80 px-4 py-2 active:bg-neutral-950"
      >
        <Text className="text-xs font-semibold text-white">{TEXTS.shorts.retryMore}</Text>
      </Pressable>
    ) : null}
    </View>
  );
}
