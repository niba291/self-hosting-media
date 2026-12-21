import { useCallback, useState } from "react";
import { MediaBrowseHeader } from "@/components/media/media-browse-header";
import { MediaQueryGrid } from "@/components/media/media-query-grid";
import { PosterCard } from "@/components/media/poster-card";
import { Tabs } from "@/components/ui/tabs";
import { POSTER_GRID } from "@/config/grid";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useMediaList } from "@/hooks/use-media";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import { useSortOrder } from "@/hooks/use-sort-order";
import type { MediaSummary } from "@/interfaces";

export default function FavoritesScreen() {
  const { layout } = useGridLayout(POSTER_GRID);
  const [tab, setTab] = useState<"videos" | "containers">("videos");
  const isCollectionsTab = tab === "containers";
  const { order, toggleOrder } = useSortOrder("desc");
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
    order,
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
      sort: "favorited",
      order,
    },
    !isCollectionsTab,
  );
  const collectionsQuery = useMediaList(
    {
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      favorite: true,
      onlyContainers: true,
      sort: "favorited",
      order,
    },
    isCollectionsTab,
  );
  const mediaQuery = isCollectionsTab ? collectionsQuery : videosQuery;

  const renderItem = useCallback(
    (item: MediaSummary) => (
      <PosterCard
        item={item}
        width={layout.cardWidth}
        favorite
        showEpisodeCount={isCollectionsTab}
        onPress={openMedia}
      />
    ),
    [layout.cardWidth, isCollectionsTab, openMedia],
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
      order={order}
      onToggleOrder={toggleOrder}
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
    <MediaQueryGrid
      query={mediaQuery}
      layout={layout}
      renderItem={renderItem}
      header={header}
      gridKey={tab}
      emptyClassName="mx-4"
      errorTitle={TEXTS.favorites.loadErrorTitle}
      emptyTitle={
        isCollectionsTab ? TEXTS.favorites.emptyCollectionsTitle : TEXTS.favorites.emptyTitle
      }
      emptyDescription={
        isCollectionsTab
          ? TEXTS.favorites.emptyCollectionsDescription
          : TEXTS.favorites.emptyDescription
      }
      hasActiveFilters={hasActiveFilters}
      onClearFilters={clearFilters}
      onRefresh={handleRefresh}
    />
  );
}
