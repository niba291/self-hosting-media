import { Image } from "expo-image";
import { useState } from "react";
import { Pressable, Text, View } from "react-native";
import { TEXTS } from "@/config/texts";
import { absoluteMediaUrl, mediaThumbnailUrl, type MediaSummary } from "@/utils/api";
import { cn } from "@/utils/cn";
import { formatDuration, formatYear } from "@/utils/format";

export interface PosterCardProps {
  item: MediaSummary;
  width: number;
  revealNsfw?: boolean;
  onPress?: () => void;
  /** Library grid only: show the year line under the title. */
  showYear?: boolean;
  /** Library grid only: container cards show episode count instead of duration. */
  showEpisodeCount?: boolean;
}

export function PosterCard({
  item,
  width,
  revealNsfw = false,
  onPress,
  showYear = false,
  showEpisodeCount = false,
}: PosterCardProps) {
  const [failedId, setFailedId] = useState<number | null>(null);
  const blurred = item.nsfw && !revealNsfw;
  const showImage = item.available && failedId !== item.id;
  const progress = Math.min(100, Math.max(0, item.progressPct));
  const watchLabel = item.watchStatus !== "none" ? TEXTS.watchStatus[item.watchStatus] : undefined;
  const posterUri = absoluteMediaUrl(item.posterUrl) ?? mediaThumbnailUrl(item.id);
  const bottomChip =
    showEpisodeCount && item.isContainer && item.episodeCount !== null
      ? item.kind === "short" || item.kind === "video"
        ? `${item.episodeCount} videos`
        : TEXTS.detail.episodesCount(item.episodeCount)
      : item.durationSecs !== null
        ? formatDuration(item.durationSecs)
        : null;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${TEXTS.kinds[item.kind]}: ${item.title}`}
      onPress={onPress}
      className="gap-1.5 active:opacity-80"
      style={{ width }}
    >
      <View
        className="overflow-hidden rounded-xl border border-neutral-200 bg-neutral-200 dark:border-neutral-800 dark:bg-neutral-800"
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

        <View className="absolute left-1.5 top-1.5 rounded-md bg-neutral-950/70 px-1.5 py-0.5">
          <Text className="text-[10px] font-semibold text-white">{TEXTS.kinds[item.kind]}</Text>
        </View>

        {watchLabel ? (
          <View className="absolute right-1.5 top-1.5 rounded-md bg-blue-600/90 px-1.5 py-0.5">
            <Text className="text-[10px] font-semibold text-white">{watchLabel}</Text>
          </View>
        ) : null}

        {bottomChip ? (
          <View
            className={cn(
              "absolute left-1.5 rounded-md bg-neutral-950/70 px-1.5 py-0.5",
              progress > 0 ? "bottom-2.5" : "bottom-1.5",
            )}
          >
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
      <Text numberOfLines={2} className="text-sm font-medium text-neutral-900 dark:text-neutral-100">
        {item.title}
      </Text>
      {showYear && item.year !== null ? (
        <Text className="text-xs text-neutral-500 dark:text-neutral-400">{formatYear(item.year)}</Text>
      ) : null}
    </Pressable>
  );
}

function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}
