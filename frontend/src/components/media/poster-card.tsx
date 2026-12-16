import { Image } from "expo-image";
import { useState } from "react";
import { Platform, Pressable, Text, View } from "react-native";
import Svg, { Defs, LinearGradient, Rect, Stop } from "react-native-svg";
import { TEXTS } from "@/config/texts";
import { absoluteMediaUrl, mediaThumbnailUrl, type MediaSummary } from "@/utils/api";
import { formatDuration } from "@/utils/format";

export interface PosterCardProps {
  item: MediaSummary;
  width: number;
  revealNsfw?: boolean;
  onPress?: () => void;
  showEpisodeCount?: boolean;
}

export function PosterCard({
  item,
  width,
  revealNsfw = false,
  onPress,
  showEpisodeCount = false,
}: PosterCardProps) {
  const [failedId, setFailedId] = useState<number | null>(null);
  const blurred = item.nsfw && !revealNsfw;
  const showImage = item.available && failedId !== item.id;
  const progress = Math.min(100, Math.max(0, item.progressPct));
  const watchLabel = item.watchStatus !== "none" ? TEXTS.watchStatus[item.watchStatus] : undefined;
  const gradientId = `posterfade-${item.id}`;
  const gradientStart = Platform.OS === "web" ? "0.7" : "0.55";
  const gradientOpacity = Platform.OS === "web" ? 0.45 : 0.85;
  const posterUri = absoluteMediaUrl(item.posterUrl) ?? mediaThumbnailUrl(item.id);
  const bottomChip =
    showEpisodeCount && item.isContainer && item.episodeCount !== null
      ? TEXTS.detail.episodesCount(item.episodeCount)
      : item.durationSecs !== null
        ? formatDuration(item.durationSecs)
        : null;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={item.title}
      onPress={onPress}
      className="active:opacity-80"
      style={{ width }}
    >
      <View
        className="overflow-hidden bg-neutral-200 dark:bg-neutral-800"
        style={{ aspectRatio: 2 / 3 }}
      >
        {showImage ? (
          <Image
            source={{ uri: posterUri }}
            style={{ width: "100%", height: "100%" }}
            contentFit="cover"
            transition={200}
            recyclingKey={String(item.id)}
            blurRadius={blurred ? 20 : 0}
            onError={() => setFailedId(item.id)}
            accessibilityLabel={item.title}
          />
        ) : (
          <View className="h-full w-full items-center justify-center">
            <Text className="text-3xl font-bold text-neutral-500 dark:text-neutral-400">{initialOf(item.title)}</Text>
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
          className="absolute bottom-4 left-4 right-4 text-sm font-semibold text-white"
        >
          {item.title}
        </Text>

        {watchLabel ? (
          <View className="absolute right-4 top-4 rounded-md bg-blue-600/90 px-1.5 py-0.5">
            <Text className="text-[10px] font-semibold text-white">{watchLabel}</Text>
          </View>
        ) : null}

        {bottomChip ? (
          <View className="absolute left-4 top-4 rounded-md bg-neutral-950/70 px-1.5 py-0.5">
            <Text className="text-[10px] font-semibold text-white">{bottomChip}</Text>
          </View>
        ) : null}

        {blurred ? (
          <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center bg-neutral-950/40">
            <Text className="rounded-full bg-neutral-950/70 px-2 py-0.5 text-[10px] font-semibold text-white">{TEXTS.common.nsfw}</Text>
          </View>
        ) : null}

        {!item.available ? (
          <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center bg-neutral-950/60">
            <Text className="rounded-md bg-neutral-950/80 px-2 py-1 text-xs font-semibold text-white">{TEXTS.common.unavailable}</Text>
          </View>
        ) : null}

        {progress > 0 ? (
          <View className="absolute bottom-0 left-0 right-0 h-1 bg-neutral-950/50">
            <View className="h-1 bg-blue-500" style={{ width: `${progress}%` }} />
          </View>
        ) : null}
      </View>
    </Pressable>
  );
}

function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}
