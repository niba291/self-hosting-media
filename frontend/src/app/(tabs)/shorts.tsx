import { useCallback } from "react";
import { ActivityIndicator, FlatList, Pressable, Text, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { ShortItem } from "@/components/player/short-item";
import { ShortsErrorState } from "@/components/player/shorts-error-state";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { Loading } from "@/components/ui/loading";
import { shortsNavOffset, useShortsFeed } from "@/hooks/use-shorts-feed";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { useTheme } from "@/hooks/use-theme";
import type { MediaSummary } from "@/interfaces";

export default function ShortsScreen() {
  const insets = useSafeAreaInsets();
  const { white } = useTheme();
  const { shuffleShorts } = useAppPreferences();
  const {
    listRef,
    items,
    currentIndex,
    pageHeight,
    isFocused,
    isScrubbing,
    isLoading,
    isError,
    errorMessage,
    isFetchingNextPage,
    canRetryNextPage,
    refetch,
    setScrubbing,
    handleLayout,
    handleLoadMore,
    handleShortEnded,
    goToIndex,
    onViewableItemsChanged,
    viewabilityConfig,
    getItemLayout,
  } = useShortsFeed({ shuffle: shuffleShorts });

  const renderItem = useCallback(
    ({ item, index }: { item: MediaSummary; index: number }) => (
      <ShortItem
        item={item}
        index={index}
        height={pageHeight}
        isActive={index === currentIndex}
        isFocused={isFocused}
        onEnded={handleShortEnded}
        onScrubChange={setScrubbing}
        onPrev={currentIndex > 0 ? () => goToIndex(currentIndex - 1) : undefined}
        onNext={currentIndex < items.length - 1 ? () => goToIndex(currentIndex + 1) : undefined}
        canGoPrev={currentIndex > 0}
        canGoNext={currentIndex < items.length - 1}
        sequenceLength={items.length}
      />
    ),
    [currentIndex, goToIndex, handleShortEnded, isFocused, items.length, pageHeight, setScrubbing],
  );

  const keyExtractor = useCallback((item: MediaSummary) => String(item.id), []);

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
        onEndReached={handleLoadMore}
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
    content = <ShortsErrorState description={errorMessage} onRetry={refetch} />;
  } else {
    content = (
      <View className="flex-1 items-center justify-center px-4">
        <EmptyState
          title={TEXTS.shorts.emptyTitle}
          description={TEXTS.shorts.emptyDescription}
          action={
            <Button variant="secondary" onPress={refetch}>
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
      style={{ paddingBottom: shortsNavOffset(insets.bottom) }}
      onLayout={handleLayout}
    >
      {content}
      {isFetchingNextPage ? (
        <View className="absolute bottom-6 left-0 right-0 items-center" pointerEvents="none">
          <ActivityIndicator color={white} />
        </View>
      ) : null}
      {canRetryNextPage ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={TEXTS.shorts.retryMoreA11y}
          onPress={handleLoadMore}
          className="absolute bottom-6 self-center rounded-full bg-neutral-950/80 px-4 py-2 active:bg-neutral-950"
        >
          <Text className="text-xs font-semibold text-white">{TEXTS.shorts.retryMore}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}
