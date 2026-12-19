import { Text, View } from "react-native";
import { EpisodeRow } from "@/components/media/episode-row";
import { SeriesCard } from "@/components/media/series-card";
import { Chip } from "@/components/ui/chip";
import { EmptyState } from "@/components/ui/empty-state";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import type { MediaSummary, SeasonSummary } from "@/api";
import type { DetailContentTab } from "@/utils/media-detail";

export interface DetailContentsProps {
  seasons: SeasonSummary[];
  activeSeason: number | null;
  episodeCount: number;
  showContentTabs: boolean;
  activeContentTab: DetailContentTab;
  activeGroupEmpty: boolean;
  contentSearch: string;
  containerRows: MediaSummary[][];
  containerCardWidth: number;
  childVideos: MediaSummary[];
  onSelectSeason: (seasonNumber: number) => void;
  onChangeSearch: (search: string) => void;
  onChangeTab: (tab: DetailContentTab) => void;
  onPressItem: (item: MediaSummary) => void;
}

export function DetailContents({
  seasons,
  activeSeason,
  episodeCount,
  showContentTabs,
  activeContentTab,
  activeGroupEmpty,
  contentSearch,
  containerRows,
  containerCardWidth,
  childVideos,
  onSelectSeason,
  onChangeSearch,
  onChangeTab,
  onPressItem,
}: DetailContentsProps) {
  const isEmpty = seasons.length === 0 || episodeCount === 0;

  return (
    <View className="gap-3">
      <Text className="text-lg font-bold text-neutral-900 dark:text-neutral-50">
        {TEXTS.detail.folderContentsTitle}
      </Text>
      {isEmpty ? (
        <EmptyState title={TEXTS.detail.noEpisodesTitle} description={TEXTS.detail.noEpisodesDescription} />
      ) : (
        <>
          {seasons.length > 1 ? (
            <View className="flex-row flex-wrap gap-2">
              {seasons.map((season) => (
                <Chip
                  key={season.seasonNumber}
                  label={season.title ?? TEXTS.detail.seasonLabel(season.seasonNumber)}
                  selected={season.seasonNumber === activeSeason}
                  onPress={() => onSelectSeason(season.seasonNumber)}
                />
              ))}
            </View>
          ) : null}
          <Input
            placeholder={TEXTS.library.searchPlaceholder}
            value={contentSearch}
            onChangeText={onChangeSearch}
            autoCapitalize="none"
            returnKeyType="search"
          />
          {showContentTabs ? (
            <View className="flex-row gap-2">
              <Chip
                label={TEXTS.detail.containersTitle}
                selected={activeContentTab === "containers"}
                onPress={() => onChangeTab("containers")}
              />
              <Chip
                label={TEXTS.detail.videosTitle}
                selected={activeContentTab === "videos"}
                onPress={() => onChangeTab("videos")}
              />
            </View>
          ) : null}
          {activeGroupEmpty ? (
            <EmptyState
              title={TEXTS.library.emptyFilteredTitle}
              description={TEXTS.library.emptyFilteredDescription}
            />
          ) : activeContentTab === "containers" ? (
            <View className="gap-3">
              {containerRows.map((row) => (
                <View key={row[0].id} className="flex-row gap-3">
                  {row.map((item) => (
                    <SeriesCard key={item.id} item={item} width={containerCardWidth} onPress={onPressItem} />
                  ))}
                </View>
              ))}
            </View>
          ) : (
            <View className="gap-3">
              {childVideos.map((episode) => (
                <EpisodeRow key={episode.id} episode={episode} onPress={onPressItem} />
              ))}
            </View>
          )}
        </>
      )}
    </View>
  );
}
