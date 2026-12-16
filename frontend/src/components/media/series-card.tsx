import { Image } from "expo-image";
import { useState } from "react";
import { Platform, Pressable, Text, View } from "react-native";
import Svg, { Defs, LinearGradient, Rect, Stop } from "react-native-svg";
import { TEXTS } from "@/config/texts";
import { absoluteMediaUrl, mediaBannerUrl, mediaThumbnailUrl, type MediaSummary } from "@/utils/api";
import { formatDuration, formatYear } from "@/utils/format";

export interface SeriesCardProps {
  item: MediaSummary;
  width: number;
  revealNsfw?: boolean;
  onPress?: () => void;
}

export function SeriesCard({ item, width, revealNsfw = false, onPress }: SeriesCardProps) {
  const [posterFailed, setPosterFailed] = useState(false);
  const [bannerFailed, setBannerFailed] = useState(false);
  const blurred = item.nsfw && !revealNsfw;
  const showPoster = item.available && !posterFailed;
  const showBanner = item.available && !bannerFailed;
  const progress = Math.min(100, Math.max(0, item.progressPct));
  const watchLabel = item.watchStatus !== "none" ? TEXTS.watchStatus[item.watchStatus] : undefined;
  const gradientId = `cardfade-${item.id}`;
  const gradientStart = Platform.OS === "web" ? "0.55" : "0";
  const gradientOpacity = Platform.OS === "web" ? 0.45 : 0.85;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={item.title}
      onPress={onPress}
      className="overflow-hidden rounded-2xl border border-neutral-200 bg-white active:opacity-90 dark:border-neutral-800 dark:bg-neutral-900"
      style={{ width }}
    >
      <View style={{ height: Math.round(width * 0.52) }} className="bg-neutral-200 dark:bg-neutral-800">
        {showBanner ? (
          <Image
            source={{ uri: absoluteMediaUrl(item.backdropUrl) ?? mediaBannerUrl(item.id) }}
            style={{ width: "100%", height: "100%" }}
            contentFit="cover"
            transition={200}
            recyclingKey={`banner-${item.id}`}
            blurRadius={blurred ? 24 : 0}
            onError={() => setBannerFailed(true)}
            accessibilityLabel={item.title}
          />
        ) : null}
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
        {showPoster ? (
          <Image
            source={{ uri: absoluteMediaUrl(item.posterUrl) ?? mediaThumbnailUrl(item.id) }}
            style={{ width: 56, aspectRatio: 2 / 3 }}
            className="rounded-md border border-neutral-200 bg-neutral-200 dark:border-neutral-800 dark:bg-neutral-800"
            contentFit="cover"
            transition={200}
            recyclingKey={String(item.id)}
            blurRadius={blurred ? 20 : 0}
            onError={() => setPosterFailed(true)}
            accessibilityLabel={item.title}
          />
        ) : (
          <View
            style={{ width: 56, aspectRatio: 2 / 3 }}
            className="items-center justify-center rounded-md border border-neutral-200 bg-neutral-200 dark:border-neutral-800 dark:bg-neutral-800"
          >
            <Text className="text-lg font-bold text-neutral-500 dark:text-neutral-400">{initialOf(item.title)}</Text>
          </View>
        )}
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

function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}
