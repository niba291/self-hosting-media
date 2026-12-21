import { useCallback, useState } from "react";
import { ActivityIndicator, FlatList, RefreshControl, View } from "react-native";
import { TAB_BAR_CLEARANCE } from "@/config/layout";
import { useTheme } from "@/hooks/use-theme";
import type { MediaGridProps, MediaSummary } from "@/interfaces";

const keyExtractor = (item: MediaSummary) => String(item.id);

export function MediaGrid({
  items,
  layout,
  renderItem,
  header = undefined,
  empty = undefined,
  hasNextPage,
  isFetchingNextPage,
  fetchNextPage,
  onRefresh,
}: MediaGridProps) {
  const { accent } = useTheme();
  const { columns, gap, paddingHorizontal } = layout;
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
      <ActivityIndicator color={accent} />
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
      contentContainerStyle={{ paddingHorizontal, paddingBottom: TAB_BAR_CLEARANCE, gap }}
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
          tintColor={accent}
          colors={[accent]}
        />
      }
    />
  );
}
