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

interface ViewableToken {
  index: number | null | undefined;
  isViewable: boolean;
}
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { ShortItem } from "@/components/player/short-item";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { Loading } from "@/components/ui/loading";
import { useReportShortProgress, useShorts } from "@/hooks/use-shorts";
import { useAppPreferences } from "@/context/app-preferences";
import { ApiError, type MediaSummary } from "@/utils/api";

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
  const { shuffleShorts } = useAppPreferences();
  const [shuffleSeed, setShuffleSeed] = useState(() => newShuffleSeed());

  useEffect(() => {
    if (shuffleShorts) {
      setShuffleSeed(newShuffleSeed());
    }
  }, [shuffleShorts]);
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
  } = useShorts({ nsfw: "exclude", seed: shuffleShorts ? shuffleSeed : undefined });

  const reportProgress = useReportShortProgress();

  useEffect(() => {
    pageHeightRef.current = pageHeight;
  }, [pageHeight]);

  useEffect(() => {
    if (items.length > 0 && activeIndex >= items.length) {
      const nextIndex = items.length - 1;
      activeIndexRef.current = nextIndex;
      setActiveIndex(nextIndex);
    }
  }, [activeIndex, items.length]);

  useEffect(() => {
    if (
      isFocused &&
      hasNextPage &&
      !isFetchingNextPage &&
      items.length > 0 &&
      activeIndex >= items.length - 3
    ) {
      void fetchNextPage();
    }
  }, [activeIndex, items.length, isFocused, hasNextPage, isFetchingNextPage, fetchNextPage]);

  const handleLayout = useCallback((event: LayoutChangeEvent) => {
    const measuredHeight = event.nativeEvent.layout.height;
    if (measuredHeight > 0 && Math.abs(measuredHeight - pageHeightRef.current) > 1) {
      pageHeightRef.current = measuredHeight;
      setPageHeight(measuredHeight);
    }
  }, []);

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

  const onViewableItemsChanged = useRef(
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
  ).current;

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
        height={pageHeight}
        isActive={index === activeIndex}
        isInWindow={Math.abs(index - activeIndex) <= 1}
        isFocused={isFocused}
        onReportProgress={reportProgress}
        onEnded={() => handleShortEnded(index)}
      />
    ),
    [activeIndex, handleShortEnded, isFocused, pageHeight, reportProgress],
  );

  const keyExtractor = useCallback((item: MediaSummary) => String(item.id), []);

  const errorMessage =
    error instanceof ApiError
      ? error.status === 404
        ? "El servidor todavía no ofrece el feed de shorts. Probá de nuevo más tarde."
        : error.message
      : "Revisá que el backend esté disponible e intentá de nuevo.";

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
        decelerationRate="fast"
        showsVerticalScrollIndicator={false}
        onViewableItemsChanged={onViewableItemsChanged}
        viewabilityConfig={viewabilityConfig}
        onEndReached={handleEndReached}
        onEndReachedThreshold={0.5}
        windowSize={5}
        initialNumToRender={3}
        maxToRenderPerBatch={3}
        removeClippedSubviews={false}
        extraData={activeIndex}
      />
    );
  } else if (isLoading) {
    content = <Loading message="Cargando shorts…" />;
  } else if (isError) {
    content = (
      <View className="flex-1 items-center justify-center px-4">
        <EmptyState
          title="No se pudieron cargar los shorts"
          description={errorMessage}
          action={
            <Button
              onPress={() => {
                void refetch();
              }}
            >
              Reintentar
            </Button>
          }
        />
      </View>
    );
  } else {
    content = (
      <View className="flex-1 items-center justify-center px-4">
        <EmptyState
          title="Todavía no hay shorts"
          description="Cuando haya videos cortos en la biblioteca, van a aparecer en este feed."
          action={
            <Button
              variant="secondary"
              onPress={() => {
                void refetch();
              }}
            >
              Actualizar
            </Button>
          }
        />
      </View>
    );
  }

  return (
    <View className="flex-1 bg-black" onLayout={handleLayout}>
      {content}
      {isFetchingNextPage ? (
        <View className="absolute bottom-6 left-0 right-0 items-center" pointerEvents="none">
          <ActivityIndicator color="#ffffff" />
        </View>
      ) : null}
      {isFetchNextPageError && hasNextPage ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel="Reintentar carga de más shorts"
          onPress={handleRetryNextPage}
          className="absolute bottom-6 self-center rounded-full bg-neutral-950/80 px-4 py-2 active:bg-neutral-950"
        >
          <Text className="text-xs font-semibold text-white">Reintentar carga</Text>
        </Pressable>
      ) : null}
    </View>
  );
}
