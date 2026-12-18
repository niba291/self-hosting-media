import { memo, useCallback } from "react";
import { FlatList, Pressable, Text, View } from "react-native";
import { ArtworkImage, FadeGradient } from "@/components/media/artwork";
import { TEXTS } from "@/config/texts";
import type { ContinueWatchingItem } from "@/utils/api";
import { posterUri } from "@/utils/media";

const CARD_WIDTH = 168;

const keyExtractor = (item: ContinueWatchingItem) => String(item.media.id);

export interface ContinueWatchingRowProps {
  items: ContinueWatchingItem[];
  onPressItem?: (mediaId: number) => void;
}

export const ContinueWatchingRow = memo(function ContinueWatchingRow({
  items,
  onPressItem,
}: ContinueWatchingRowProps) {
  const renderItem = useCallback(
    ({ item }: { item: ContinueWatchingItem }) => (
      <ContinueWatchingCard item={item} onPress={onPressItem} />
    ),
    [onPressItem],
  );

  return (
    <View className="gap-2">
      <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">
        {TEXTS.continueWatching.title}
      </Text>
      <FlatList
        horizontal
        data={items}
        keyExtractor={keyExtractor}
        showsHorizontalScrollIndicator={false}
        contentContainerStyle={{ gap: 12 }}
        renderItem={renderItem}
        initialNumToRender={4}
        maxToRenderPerBatch={4}
        windowSize={5}
      />
    </View>
  );
});

interface ContinueWatchingCardProps {
  item: ContinueWatchingItem;
  onPress?: (mediaId: number) => void;
}

const ContinueWatchingCard = memo(function ContinueWatchingCard({
  item,
  onPress,
}: ContinueWatchingCardProps) {
  const progress = Math.min(100, Math.max(0, item.progressPct));

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={TEXTS.continueWatching.itemA11y(item.media.title)}
      onPress={onPress ? () => onPress(item.media.id) : undefined}
      className="active:opacity-80"
      style={{ width: CARD_WIDTH }}
    >
      <View
        className="overflow-hidden rounded-lg border border-neutral-200 bg-neutral-200 dark:border-neutral-800 dark:bg-neutral-800"
        style={{ aspectRatio: 16 / 9 }}
      >
        <ArtworkImage
          uri={posterUri(item.media)}
          title={item.media.title}
          available={item.media.available}
          recyclingKey={String(item.media.id)}
          fallbackClassName="text-2xl font-bold text-neutral-500 dark:text-neutral-400"
        />
        <FadeGradient preset="row" />
        <Text numberOfLines={2} className="absolute bottom-4 left-4 right-4 text-xs font-semibold text-white">
          {item.media.title}
        </Text>
        <View className="absolute bottom-0 left-0 right-0 h-1 bg-neutral-950/50">
          <View className="h-1 bg-blue-500" style={{ width: `${progress}%` }} />
        </View>
      </View>
    </Pressable>
  );
});
