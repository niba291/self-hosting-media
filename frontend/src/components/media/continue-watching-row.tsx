import { Image } from "expo-image";
import { useState } from "react";
import { FlatList, Platform, Pressable, Text, View } from "react-native";
import Svg, { Defs, LinearGradient, Rect, Stop } from "react-native-svg";
import { TEXTS } from "@/config/texts";
import { absoluteMediaUrl, mediaThumbnailUrl, type ContinueWatchingItem } from "@/utils/api";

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
  const gradientId = `continuefade-${item.media.id}`;
  const gradientStart = Platform.OS === "web" ? "0.7" : "0.55";
  const gradientOpacity = Platform.OS === "web" ? 0.45 : 0.85;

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
        {showImage ? (
          <Image
            source={{ uri: absoluteMediaUrl(item.media.posterUrl) ?? mediaThumbnailUrl(item.media.id) }}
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
        <Svg
          width="100%"
          height="100%"
          style={{ position: "absolute", top: 0, left: 0, right: 0, bottom: 0 }}
          pointerEvents="none"
        >
          <Defs>
            <LinearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
              <Stop offset={gradientStart} stopColor="#000000" stopOpacity="0" />
              <Stop offset="1" stopColor="#000000" stopOpacity={gradientOpacity} />
            </LinearGradient>
          </Defs>
          <Rect x="0" y="0" width="100%" height="100%" fill={`url(#${gradientId})`} />
        </Svg>
        <Text
          numberOfLines={2}
          className="absolute bottom-4 left-4 right-4 text-xs font-semibold text-white"
        >
          {item.media.title}
        </Text>
        <View className="absolute bottom-0 left-0 right-0 h-1 bg-neutral-950/50">
          <View className="h-1 bg-blue-500" style={{ width: `${progress}%` }} />
        </View>
      </View>
    </Pressable>
  );
}

function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}
