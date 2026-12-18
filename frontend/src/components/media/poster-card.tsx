import { Pressable, Text, View } from "react-native";
import { ArtworkImage, FadeGradient } from "@/components/media/artwork";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import type { MediaSummary } from "@/utils/api";
import { formatDuration } from "@/utils/format";
import { posterUri } from "@/utils/media";

export interface PosterCardProps {
  item: MediaSummary;
  width: number;
  onPress?: () => void;
  showEpisodeCount?: boolean;
  favorite?: boolean;
}

export function PosterCard({
  item,
  width,
  onPress,
  showEpisodeCount = false,
  favorite = item.favorite,
}: PosterCardProps) {
  const progress = Math.min(100, Math.max(0, item.progressPct));
  const watchLabel = item.watchStatus !== "none" ? TEXTS.watchStatus[item.watchStatus] : undefined;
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
      <View className="overflow-hidden bg-neutral-200 dark:bg-neutral-800" style={{ aspectRatio: 2 / 3 }}>
        <ArtworkImage
          uri={posterUri(item)}
          title={item.title}
          available={item.available}
          recyclingKey={String(item.id)}
        />
        <FadeGradient id={`posterfade-${item.id}`} preset="poster" />

        <Text numberOfLines={2} className="absolute bottom-4 left-4 right-4 text-sm font-semibold text-white">
          {item.title}
        </Text>

        {watchLabel || favorite ? (
          <View className="absolute right-4 top-4 items-end gap-1">
            {favorite ? (
              <View
                accessibilityLabel={TEXTS.detail.favoriteAdd}
                className="h-6 w-6 items-center justify-center rounded-full bg-neutral-950/70"
              >
                <Icon name="heart" size={14} color="#f87171" />
              </View>
            ) : null}
            {watchLabel ? (
              <View className="rounded-md bg-blue-600/90 px-1.5 py-0.5">
                <Text className="text-[10px] font-semibold text-white">{watchLabel}</Text>
              </View>
            ) : null}
          </View>
        ) : null}

        {bottomChip ? (
          <View className="absolute left-4 top-4 rounded-md bg-neutral-950/70 px-1.5 py-0.5">
            <Text className="text-[10px] font-semibold text-white">{bottomChip}</Text>
          </View>
        ) : null}

        {!item.available ? (
          <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center bg-neutral-950/60">
            <Text className="rounded-md bg-neutral-950/80 px-2 py-1 text-xs font-semibold text-white">
              {TEXTS.common.unavailable}
            </Text>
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
