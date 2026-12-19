import { Pressable, Text, View } from "react-native";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { TEXTS } from "@/config/texts";
import type { MediaDetail } from "@/api";
import { formatYear } from "@/utils/format";

export interface DetailInfoProps {
  detail: MediaDetail;
  saveError: boolean;
  showUnavailable: boolean;
  externalError: string | null;
  onOpenParent: (id: number) => void;
  onOpenRating: () => void;
}

export function DetailInfo({
  detail,
  saveError,
  showUnavailable,
  externalError,
  onOpenParent,
  onOpenRating,
}: DetailInfoProps) {
  const progress = Math.min(100, Math.max(0, detail.progressPct));
  const parentId = detail.parentId;
  const episodeLabel =
    detail.episodes.every((episode) => episode.episodeNumber === null)
      ? `${detail.episodeCount ?? detail.episodes.length} videos`
      : TEXTS.detail.episodesCount(detail.episodeCount ?? detail.episodes.length);

  return (
    <>
      <View className="-mt-2 gap-2">
        <View className="flex-row items-start gap-3">
          <View className="flex-1 gap-1">
            {parentId !== null && detail.parentTitle ? (
              <Pressable
                accessibilityRole="link"
                accessibilityLabel={detail.parentTitle}
                onPress={() => onOpenParent(parentId)}
              >
                <Text className="text-sm font-semibold text-blue-600 dark:text-blue-400">
                  {detail.parentTitle}
                </Text>
              </Pressable>
            ) : null}
            <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{detail.title}</Text>
          </View>
        </View>
        {saveError ? (
          <Text className="text-xs text-red-600 dark:text-red-400">{TEXTS.detail.saveError}</Text>
        ) : null}
        <View className="flex-row flex-wrap gap-1.5">
          {detail.year !== null ? <Badge label={formatYear(detail.year)} /> : null}
          <Badge label={episodeLabel} />
          {detail.seasonCount !== null && detail.seasonCount > 1 ? (
            <Badge
              label={`${detail.seasonCount} ${detail.seasonCount === 1 ? "temporada" : "temporadas"}`}
            />
          ) : null}
          {!detail.available ? <Badge label={TEXTS.common.unavailable} /> : null}
        </View>
        {progress > 0 ? (
          <View className="gap-1">
            <View className="h-1.5 overflow-hidden rounded-full bg-neutral-200 dark:bg-neutral-800">
              <View className="h-1.5 bg-blue-500" style={{ width: `${progress}%` }} />
            </View>
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">
              {TEXTS.common.percentSeen(progress)}
            </Text>
          </View>
        ) : null}
      </View>

      {showUnavailable ? (
        <Card className="gap-1">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">
            {TEXTS.common.unavailable}
          </Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            {TEXTS.detail.unavailableDescription}
          </Text>
        </Card>
      ) : null}

      <View className="gap-1">
        <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
          {TEXTS.detail.synopsisLabel}
        </Text>
        <Text className="text-sm leading-5 text-neutral-700 dark:text-neutral-200">
          {detail.description ?? TEXTS.detail.noDescription}
        </Text>
      </View>

      {detail.ratingUrl ? (
        <View className="gap-2">
          <View className="flex-row flex-wrap gap-2">
            <Button variant="secondary" size="sm" onPress={onOpenRating}>
              {TEXTS.detail.viewExternalRating}
            </Button>
          </View>
          {externalError ? (
            <Text className="text-xs text-red-600 dark:text-red-400">{externalError}</Text>
          ) : null}
        </View>
      ) : null}
    </>
  );
}
