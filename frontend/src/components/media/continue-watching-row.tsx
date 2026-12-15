import { Image } from "expo-image";
import { useState } from "react";
import { FlatList, Pressable, Text, View } from "react-native";
import { TEXTS } from "@/config/texts";
import { mediaThumbnailUrl, type ContinueWatchingItem } from "@/utils/api";

const CARD_WIDTH = 168;

export interface ContinueWatchingRowProps {
  items: ContinueWatchingItem[];
  onPressItem?: (mediaId: number) => void;
}

export function ContinueWatchingRow({ items, onPressItem }: ContinueWatchingRowProps) {
  return (
    <View className="gap-2">
      <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.continueWatching.title}</Text>
      <FlatList
        horizontal
        data={items}
        keyExtractor={(item) => String(item.media.id)}
        showsHorizontalScrollIndicator={false}
        contentContainerStyle={{ gap: 12 }}
        renderItem={({ item }) => <ContinueWatchingCard item={item} onPress={onPressItem} />}
      />
    </View>
  );
}

interface ContinueWatchingCardProps {
  item: ContinueWatchingItem;
  onPress?: (mediaId: number) => void;
}

function ContinueWatchingCard({ item, onPress }: ContinueWatchingCardProps) {
  const [failedId, setFailedId] = useState<number | null>(null);
  const progress = Math.min(100, Math.max(0, item.progressPct));
  const showImage = item.media.available && failedId !== item.media.id;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={TEXTS.continueWatching.itemA11y(item.media.title)}
      onPress={onPress ? () => onPress(item.media.id) : undefined}
      className="gap-1.5 active:opacity-80"
      style={{ width: CARD_WIDTH }}
    >
      <View
        className="overflow-hidden rounded-lg border border-neutral-200 bg-neutral-200 dark:border-neutral-800 dark:bg-neutral-800"
        style={{ aspectRatio: 16 / 9 }}
      >
        {showImage ? (
          <Image
            source={{ uri: mediaThumbnailUrl(item.media.id) }}
            style={{ width: "100%", height: "100%" }}
            contentFit="cover"
            transition={200}
            recyclingKey={String(item.media.id)}
            onError={() => setFailedId(item.media.id)}
            accessibilityLabel={item.media.title}
          />
        ) : (
          <View className="h-full w-full items-center justify-center">
            <Text className="text-2xl font-bold text-neutral-500 dark:text-neutral-400">
              {initialOf(item.media.title)}
            </Text>
          </View>
        )}
        <View className="absolute bottom-0 left-0 right-0 h-1 bg-neutral-950/50">
          <View className="h-1 bg-blue-500" style={{ width: `${progress}%` }} />
        </View>
      </View>
      <Text numberOfLines={2} className="text-xs font-medium text-neutral-900 dark:text-neutral-100">
        {item.media.title}
      </Text>
      {item.media.parentTitle ? (
        <Text numberOfLines={1} className="text-[11px] text-neutral-500 dark:text-neutral-400">
          {item.media.parentTitle}
          {item.media.seasonNumber !== null && item.media.episodeNumber !== null
            ? ` · ${TEXTS.detail.seasonEpisodeLabel(item.media.seasonNumber, item.media.episodeNumber)}`
            : item.media.episodeNumber !== null
              ? ` · ${TEXTS.detail.episodeLabel(item.media.episodeNumber)}`
              : ""}
        </Text>
      ) : null}
    </Pressable>
  );
}

function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}
