import { memo } from "react";
import { Pressable, Text, View } from "react-native";
import { ArtworkImage, FadeGradient } from "@/components/media/artwork";
import { OverlayBadge } from "@/components/ui/overlay-badge";
import { ProgressBar } from "@/components/ui/progress-bar";
import { UnavailableOverlay } from "@/components/ui/unavailable-overlay";
import { TEXTS } from "@/config/texts";
import type { PosterCardProps } from "@/interfaces";
import { formatDuration } from "@/utils/format";
import { clampProgress, posterUri } from "@/utils/media";

export const PosterCard = memo(function PosterCard({
  item,
  width,
  onPress,
  showEpisodeCount = false,
  favorite = item.favorite,
}: PosterCardProps) {
  const progress = clampProgress(item.progressPct);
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
      onPress={onPress ? () => onPress(item) : undefined}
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
        <FadeGradient preset="poster" />

        <Text numberOfLines={2} className="absolute bottom-4 left-4 right-4 text-sm font-semibold text-white">
          {item.title}
        </Text>

        {watchLabel || favorite ? (
          <View className="absolute right-4 top-4 items-end gap-1">
            {watchLabel ? <OverlayBadge label={watchLabel} tone="blue" /> : null}
          </View>
        ) : null}

        {bottomChip ? (
          <View className="absolute left-4 top-4">
            <OverlayBadge label={bottomChip} />
          </View>
        ) : null}

        {!item.available ? <UnavailableOverlay label={TEXTS.common.unavailable} /> : null}

        {progress > 0 ? (
          <ProgressBar
            progressPct={progress}
            trackClassName="absolute bottom-0 left-0 right-0 h-1 bg-neutral-950/50"
          />
        ) : null}
      </View>
    </Pressable>
  );
});
