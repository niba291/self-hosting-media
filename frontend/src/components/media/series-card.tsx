import { Pressable, Text, View } from "react-native";
import { ArtworkImage, FadeGradient } from "@/components/media/artwork";
import { TEXTS } from "@/config/texts";
import type { MediaSummary } from "@/utils/api";
import { formatDuration, formatYear } from "@/utils/format";
import { bannerUri, posterUri } from "@/utils/media";

export interface SeriesCardProps {
  item: MediaSummary;
  width: number;
  revealNsfw?: boolean;
  onPress?: () => void;
}

export function SeriesCard({ item, width, revealNsfw = false, onPress }: SeriesCardProps) {
  const blurred = item.nsfw && !revealNsfw;
  const progress = Math.min(100, Math.max(0, item.progressPct));
  const watchLabel = item.watchStatus !== "none" ? TEXTS.watchStatus[item.watchStatus] : undefined;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={item.title}
      onPress={onPress}
      className="overflow-hidden rounded-2xl border border-neutral-200 bg-white active:opacity-90 dark:border-neutral-800 dark:bg-neutral-900"
      style={{ width }}
    >
      <View style={{ height: Math.round(width * 0.52) }} className="bg-neutral-200 dark:bg-neutral-800">
        <ArtworkImage
          uri={bannerUri(item)}
          title={item.title}
          available={item.available}
          blurred={blurred}
          recyclingKey={`banner-${item.id}`}
          showFallback={false}
        />
        <FadeGradient id={`cardfade-${item.id}`} preset="banner" />
        {watchLabel ? (
          <View className="absolute right-3 top-3 rounded-md bg-blue-600/90 px-1.5 py-0.5">
            <Text className="text-[10px] font-semibold text-white">{watchLabel}</Text>
          </View>
        ) : null}
        {blurred ? (
          <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center bg-neutral-950/40">
            <Text className="rounded-full bg-neutral-950/70 px-2 py-0.5 text-[10px] font-semibold text-white">
              {TEXTS.common.nsfw}
            </Text>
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
      <View className="flex-row gap-2.5 p-3" style={{ marginTop: -36 }}>
        <ArtworkImage
          uri={posterUri(item)}
          title={item.title}
          available={item.available}
          blurred={blurred}
          recyclingKey={String(item.id)}
          className="rounded-md border border-neutral-200 bg-neutral-200 dark:border-neutral-800 dark:bg-neutral-800"
          style={{ width: 56, aspectRatio: 2 / 3 }}
          fallbackClassName="text-lg font-bold text-neutral-500 dark:text-neutral-400"
        />
        <View className="flex-1 gap-1">
          <Text numberOfLines={2} className="text-sm font-semibold text-neutral-900 dark:text-neutral-100">
            {item.title}
          </Text>
          <View className="flex-row flex-wrap items-center gap-1.5">
            {item.year !== null ? (
              <Text className="text-xs text-neutral-500 dark:text-neutral-400">{formatYear(item.year)}</Text>
            ) : null}
            {item.durationSecs !== null ? (
              <Text className="text-xs text-neutral-500 dark:text-neutral-400">
                {formatDuration(item.durationSecs)}
              </Text>
            ) : null}
            {item.isContainer ? (
              <Text className="text-xs text-neutral-500 dark:text-neutral-400">
                {TEXTS.detail.episodesCount(item.episodeCount ?? 0)}
              </Text>
            ) : null}
            {!item.isContainer
              ? item.tags.slice(0, 2).map((tag) => (
                  <View key={tag} className="rounded-full bg-neutral-200 px-1.5 py-0.5 dark:bg-neutral-800">
                    <Text className="text-[10px] font-medium text-neutral-700 dark:text-neutral-200">{tag}</Text>
                  </View>
                ))
              : null}
          </View>
          {!item.isContainer ? (
            <Text numberOfLines={3} className="text-xs leading-4 text-neutral-600 dark:text-neutral-300">
              {item.description ?? TEXTS.detail.noDescription}
            </Text>
          ) : null}
        </View>
      </View>
    </Pressable>
  );
}
