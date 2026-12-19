import { useCallback, useState } from "react";
import { SafeAreaView } from "react-native-safe-area-context";
import { MediaBrowseHeader } from "@/components/media/media-browse-header";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { PosterCard } from "@/components/media/poster-card";
import { Tabs } from "@/components/ui/tabs";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useMediaList } from "@/hooks/use-media";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { MediaSummary } from "@/interfaces";

const GRID_GAP = 0;
const GRID_PADDING = 0;
const columnsForWidth = (width: number) => (width < 500 ? 2 : width < 800 ? 3 : 5);

export default function FavoritesScreen() {
  const { columns, cardWidth } = useGridLayout({
    gap: GRID_GAP,
    padding: GRID_PADDING,
    columnsForWidth,
  });
  const [tab, setTab] = useState<"videos" | "containers">("videos");
  const isCollectionsTab = tab === "containers";
  const {
    tag,
    setTag,
    searchText,
    setSearchText,
    debouncedQuery,
    hasQuery,
    hasActiveFilters,
    tagsQuery,
    clearFilters,
    openMedia,
  } = useMediaBrowse({
    source: "favorites",
    tagsParams: isCollectionsTab
      ? { favorite: true, onlyContainers: true }
      : { favorite: true, includeContainers: false },
  });

  const videosQuery = useMediaList(
    {
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      favorite: true,
      includeContainers: false,
    },
    !isCollectionsTab,
  );
  const collectionsQuery = useMediaList(
    {
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      favorite: true,
      onlyContainers: true,
    },
    isCollectionsTab,
  );
  const mediaQuery = isCollectionsTab ? collectionsQuery : videosQuery;

  const renderItem = useCallback(
    (item: MediaSummary) => (
      <PosterCard
        item={item}
        width={cardWidth}
        favorite
        showEpisodeCount={isCollectionsTab}
        onPress={openMedia}
      />
    ),
    [cardWidth, isCollectionsTab, openMedia],
  );

  const handleRefresh = () => Promise.all([mediaQuery.refetch(), tagsQuery.refetch()]);

  const header = (
    <MediaBrowseHeader
      title={TEXTS.favorites.title}
      searchPlaceholder={TEXTS.favorites.searchPlaceholder}
      searchText={searchText}
      onChangeSearchText={setSearchText}
      tags={tagsQuery.items}
      selectedTag={tag}
      onSelectTag={setTag}
      listTitle={
        isCollectionsTab ? TEXTS.favorites.collectionsListTitle : TEXTS.favorites.listTitle
      }
    >
      <Tabs
        tabs={[
          { value: "videos", label: TEXTS.favorites.tabVideos },
          { value: "containers", label: TEXTS.favorites.tabCollections },
        ]}
        value={tab}
        onChange={setTab}
      />
    </MediaBrowseHeader>
  );

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <MediaGrid
        key={tab}
        items={mediaQuery.items}
        columns={columns}
        cardWidth={cardWidth}
        gap={GRID_GAP}
        paddingHorizontal={GRID_PADDING}
        renderItem={renderItem}
        header={header}
        empty={
          <MediaGridEmpty
            className="mx-4"
            isLoading={mediaQuery.isLoading}
            isError={mediaQuery.isError}
            error={mediaQuery.error}
            hasActiveFilters={hasActiveFilters}
            onRetry={() => {
              void mediaQuery.refetch();
            }}
            onClearFilters={clearFilters}
            columns={columns}
            cardWidth={cardWidth}
            emptyTitle={
              isCollectionsTab
                ? TEXTS.favorites.emptyCollectionsTitle
                : TEXTS.favorites.emptyTitle
            }
            emptyDescription={
              isCollectionsTab
                ? TEXTS.favorites.emptyCollectionsDescription
                : TEXTS.favorites.emptyDescription
            }
          />
        }
        hasNextPage={mediaQuery.hasNextPage}
        isFetchingNextPage={mediaQuery.isFetchingNextPage}
        fetchNextPage={mediaQuery.fetchNextPage}
        onRefresh={handleRefresh}
      />
    </SafeAreaView>
  );
}
