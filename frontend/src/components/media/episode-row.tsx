import { memo } from "react";
import { Pressable, Text, View } from "react-native";
import { ArtworkImage } from "@/components/media/artwork";
import { Icon } from "@/components/ui/icon";
import { ProgressBar } from "@/components/ui/progress-bar";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { EpisodeRowProps } from "@/interfaces";
import { formatDuration } from "@/utils/format";
import { clampProgress, episodeLabel, posterUri } from "@/utils/media";

export const EpisodeRow = memo(function EpisodeRow({ episode, onPress }: EpisodeRowProps) {
  const { chevron } = useTheme();
  const progress = clampProgress(episode.progressPct);
  const numberLabel = episodeLabel(episode);

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${numberLabel}: ${episode.title}`}
      onPress={onPress ? () => onPress(episode) : undefined}
      className="flex-row items-center gap-3 rounded-xl border border-neutral-200 bg-white p-2 active:opacity-80 dark:border-neutral-800 dark:bg-neutral-900"
    >
      <ArtworkImage
        uri={posterUri(episode)}
        title={episode.title}
        available={episode.available}
        recyclingKey={String(episode.id)}
        className="aspect-video w-28 shrink-0 overflow-hidden rounded-lg bg-neutral-200 dark:bg-neutral-800"
        fallback={episode.episodeNumber !== null ? String(episode.episodeNumber) : undefined}
        fallbackClassName="text-lg font-bold text-neutral-500 dark:text-neutral-400"
      />
      <View className="flex-1 gap-1">
        <View className="flex-row flex-wrap items-center gap-1.5">
          <Text className="text-xs font-semibold text-neutral-500 dark:text-neutral-400">{numberLabel}</Text>
          {episode.watchStatus !== "none" ? (
            <Text className="text-xs font-medium text-blue-600 dark:text-blue-400">
              {TEXTS.watchStatus[episode.watchStatus]}
            </Text>
          ) : null}
          {!episode.available ? (
            <Text className="text-xs font-medium text-red-600 dark:text-red-400">{TEXTS.common.unavailable}</Text>
          ) : null}
        </View>
        <Text numberOfLines={2} className="text-sm font-semibold text-neutral-900 dark:text-neutral-100">
          {episode.title}
        </Text>
        <View className="flex-row flex-wrap items-center gap-2">
          {episode.durationSecs !== null ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">
              {formatDuration(episode.durationSecs)}
            </Text>
          ) : null}
          {progress > 0 ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">{TEXTS.common.percentSeen(progress)}</Text>
          ) : null}
        </View>
        {progress > 0 ? (
          <ProgressBar
            progressPct={progress}
            trackClassName="h-1 rounded-full bg-neutral-200 dark:bg-neutral-800"
          />
        ) : null}
      </View>
      <Icon name="chevron-right" size={20} color={chevron} />
    </Pressable>
  );
});
