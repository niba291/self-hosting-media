import { useMemo } from "react";
import { View } from "react-native";
import { EpisodeRow } from "@/components/media/episode-row";
import { SeriesCard } from "@/components/media/series-card";
import type { ContainerRowsProps, ContentRowProps, VideoRowsProps } from "@/interfaces";
import { chunkItems } from "@/utils/media-detail";

export function ContentRow({ items, cardWidth, onPressItem }: ContentRowProps) {
  if (items.length === 1 && !items[0].isContainer) {
    return <EpisodeRow episode={items[0]} onPress={onPressItem} />;
  }
  return (
    <View className="flex-row gap-3">
      {items.map((item) => (
        <SeriesCard key={item.id} item={item} width={cardWidth} onPress={onPressItem} />
      ))}
    </View>
  );
}

export function ContainerRows({ items, cardWidth, onPressItem }: ContainerRowsProps) {
  const rows = useMemo(() => chunkItems(items, 2), [items]);
  return (
    <View className="gap-3">
      {rows.map((row) => (
        <ContentRow key={row[0].id} items={row} cardWidth={cardWidth} onPressItem={onPressItem} />
      ))}
    </View>
  );
}

export function VideoRows({ items, onPressItem }: VideoRowsProps) {
  return (
    <View className="gap-3">
      {items.map((item) => (
        <EpisodeRow key={item.id} episode={item} onPress={onPressItem} />
      ))}
    </View>
  );
}
