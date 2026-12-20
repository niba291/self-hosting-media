import { useCallback } from "react";
import { useRouter } from "expo-router";
import { ContinueWatchingRow } from "@/components/media/continue-watching-row";
import { MediaBrowseHeader } from "@/components/media/media-browse-header";
import { MediaQueryGrid } from "@/components/media/media-query-grid";
import { PosterCard } from "@/components/media/poster-card";
import { POSTER_GRID } from "@/config/grid";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useContinueWatching, useMediaList } from "@/hooks/use-media";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { MediaSummary } from "@/interfaces";
import { playerHref } from "@/utils/media";

export default function HomeScreen() {
  const { layout } = useGridLayout(POSTER_GRID);
  const router = useRouter();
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
  } = useMediaBrowse({ source: "home" });

  const mediaQuery = useMediaList({
    tag,
    q: hasQuery ? debouncedQuery : undefined,
    includeContainers: false,
  });
  const continueQuery = useContinueWatching();

  const openPlayer = useCallback(
    (id: number) => {
      router.push(playerHref(id, { source: "continue" }));
    },
    [router],
  );

  const renderItem = useCallback(
    (item: MediaSummary) => <PosterCard item={item} width={layout.cardWidth} onPress={openMedia} />,
    [layout.cardWidth, openMedia],
  );

  const handleRefresh = () =>
    Promise.all([mediaQuery.refetch(), tagsQuery.refetch(), continueQuery.refetch()]);

  const header = (
    <MediaBrowseHeader
      title={TEXTS.home.title}
      searchPlaceholder={TEXTS.home.searchPlaceholder}
      searchText={searchText}
      onChangeSearchText={setSearchText}
      tags={tagsQuery.items}
      selectedTag={tag}
      onSelectTag={setTag}
      listTitle={TEXTS.home.latestTitle}
    >
      {continueQuery.items.length > 0 ? (
        <ContinueWatchingRow items={continueQuery.items} onPressItem={openPlayer} />
      ) : null}
    </MediaBrowseHeader>
  );

  return (
    <MediaQueryGrid
      query={mediaQuery}
      layout={layout}
      renderItem={renderItem}
      header={header}
      emptyClassName="mx-4"
      errorTitle={TEXTS.home.loadErrorTitle}
      emptyTitle={TEXTS.library.emptyTitle}
      emptyDescription={TEXTS.library.emptyDescription}
      hasActiveFilters={hasActiveFilters}
      onClearFilters={clearFilters}
      onRefresh={handleRefresh}
    />
  );
}
