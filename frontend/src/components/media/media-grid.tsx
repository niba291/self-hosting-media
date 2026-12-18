import { useCallback, useState, type ReactElement } from "react";
import { ActivityIndicator, FlatList, RefreshControl, View } from "react-native";
import type { MediaSummary } from "@/utils/api";

interface MediaGridProps {
  items: MediaSummary[];
  columns: number;
  cardWidth: number;
  gap: number;
  paddingHorizontal: number;
  renderItem: (item: MediaSummary) => ReactElement;
  header?: ReactElement | null;
  empty?: ReactElement | null;
  hasNextPage: boolean | undefined;
  isFetchingNextPage: boolean;
  fetchNextPage: () => unknown;
  onRefresh: () => Promise<unknown>;
}

const keyExtractor = (item: MediaSummary) => String(item.id);

export function MediaGrid({
  items,
  columns,
  cardWidth,
  gap,
  paddingHorizontal,
  renderItem,
  header = undefined,
  empty = undefined,
  hasNextPage,
  isFetchingNextPage,
  fetchNextPage,
  onRefresh,
}: MediaGridProps) {
  const [refreshing, setRefreshing] = useState(false);

  const handleRefresh = async () => {
    setRefreshing(true);
    try {
      await onRefresh();
    } finally {
      setRefreshing(false);
    }
  };

  const handleEndReached = useCallback(() => {
    if (hasNextPage && !isFetchingNextPage) {
      void fetchNextPage();
    }
  }, [hasNextPage, isFetchingNextPage, fetchNextPage]);

  const renderFlatItem = useCallback(
    ({ item }: { item: MediaSummary }) => renderItem(item),
    [renderItem],
  );

  const footerComponent = isFetchingNextPage ? (
    <View className="items-center py-4">
      <ActivityIndicator color="#3b82f6" />
    </View>
  ) : undefined;

  return (
    <FlatList
      key={`grid-${columns}`}
      data={items}
      keyExtractor={keyExtractor}
      numColumns={columns}
      renderItem={renderFlatItem}
      initialNumToRender={columns * 3}
      maxToRenderPerBatch={columns * 2}
      windowSize={5}
      columnWrapperStyle={{ gap }}
      contentContainerStyle={{ paddingHorizontal, paddingBottom: 120, gap }}
      ListHeaderComponent={header ?? undefined}
      ListEmptyComponent={empty ?? undefined}
      ListFooterComponent={footerComponent}
      onEndReached={handleEndReached}
      onEndReachedThreshold={0.6}
      keyboardShouldPersistTaps="handled"
      showsVerticalScrollIndicator={false}
      refreshControl={
        <RefreshControl
          refreshing={refreshing}
          onRefresh={() => {
            void handleRefresh();
          }}
          tintColor="#3b82f6"
          colors={["#3b82f6"]}
        />
      }
    />
  );
}
