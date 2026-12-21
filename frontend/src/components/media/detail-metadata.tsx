import { Pressable, Text, View } from "react-native";
import { Badge } from "@/components/ui/badge";
import { TEXTS } from "@/config/texts";
import type { DetailMetadataProps } from "@/interfaces";
import { formatYear } from "@/utils/format";
import { isCollectionNameTag } from "@/utils/media-detail";

function episodesLabel(detail: DetailMetadataProps["detail"]): string {
  const count = detail.episodeCount ?? detail.episodes.length;
  return detail.episodes.every((episode) => episode.episodeNumber === null)
    ? TEXTS.detail.videosCount(count)
    : TEXTS.detail.episodesCount(count);
}

export function DetailMetadata({ detail, saveError, onOpenParent }: DetailMetadataProps) {
  const parentId = detail.parentId;
  const episodeLabel = episodesLabel(detail);
  const visibleTags = detail.isContainer
    ? detail.tags.filter((tag) => !isCollectionNameTag(tag, detail.title))
    : [];

  return (
    <>
      <View className="flex-row items-start gap-3">
        <View className="flex-1 gap-1">
          {parentId !== null && detail.parentTitle ? (
            <Pressable
              accessibilityRole="link"
              accessibilityLabel={detail.parentTitle}
              onPress={() => onOpenParent(parentId)}
            >
              <Text className="text-sm font-semibold text-active">
                {detail.parentTitle}
              </Text>
            </Pressable>
          ) : null}
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">
            {detail.title}
          </Text>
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
            label={TEXTS.detail.seasonsCount(detail.seasonCount)}
          />
        ) : null}
        {!detail.available ? <Badge label={TEXTS.common.unavailable} /> : null}
      </View>
      {visibleTags.length > 0 ? (
        <View className="gap-1.5">
          <Text className="text-xs font-semibold text-neutral-500 dark:text-neutral-400">
            {TEXTS.common.tagsLabel}
          </Text>
          <View className="flex-row flex-wrap gap-1.5">
            {visibleTags.map((tag) => (
              <Badge key={tag} label={tag} />
            ))}
          </View>
        </View>
      ) : null}
    </>
  );
}
