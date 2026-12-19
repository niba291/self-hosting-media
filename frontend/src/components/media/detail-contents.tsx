import { Text, View } from "react-native";
import { EpisodeRow } from "@/components/media/episode-row";
import { SearchSortBar } from "@/components/media/search-sort-bar";
import { SeriesCard } from "@/components/media/series-card";
import { Chip } from "@/components/ui/chip";
import { EmptyState } from "@/components/ui/empty-state";
import { Tabs } from "@/components/ui/tabs";
import { DETAIL_SORT_OPTIONS } from "@/config/sort-options";
import { TEXTS } from "@/config/texts";
import type { DetailContentsProps } from "@/interfaces";

export function DetailContents({
  seasons,
  activeSeason,
  episodeCount,
  showContentTabs,
  activeContentTab,
  activeGroupEmpty,
  contentSearch,
  detailSort,
  detailOrder,
  containerRows,
  containerCardWidth,
  childVideos,
  onSelectSeason,
  onChangeSearch,
  onChangeDetailSort,
  onToggleDetailOrder,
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
          <SearchSortBar
            placeholder={TEXTS.library.searchPlaceholder}
            search={contentSearch}
            onChangeSearch={onChangeSearch}
            options={DETAIL_SORT_OPTIONS}
            sort={detailSort}
            order={detailOrder}
            onChangeSort={onChangeDetailSort}
            onToggleOrder={onToggleDetailOrder}
          />
          {showContentTabs ? (
            <Tabs
              tabs={[
                { value: "containers", label: TEXTS.detail.containersTitle },
                { value: "videos", label: TEXTS.detail.videosTitle },
              ]}
              value={activeContentTab}
              onChange={onChangeTab}
            />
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
