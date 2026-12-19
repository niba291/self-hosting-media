import { useCallback, useMemo } from "react";
import { ActivityIndicator, Text } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { LibrarySortControls } from "@/components/media/library-sort-controls";
import { MediaBrowseHeader } from "@/components/media/media-browse-header";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { SeriesCard } from "@/components/media/series-card";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useLibrarySort } from "@/hooks/use-library-sort";
import { useLibraryList, useMediaList } from "@/hooks/use-media";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { LibraryFilters, MediaSummary } from "@/interfaces";

const GRID_GAP = 12;
const GRID_PADDING = 16;
const columnsForWidth = (width: number) => (width < 768 ? 2 : 3);

export default function LibraryScreen() {
  const { layout } = useGridLayout({
    gap: GRID_GAP,
    padding: GRID_PADDING,
    columnsForWidth,
  });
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
  } = useMediaBrowse();
  const { sort, order, setSort, toggleOrder } = useLibrarySort();

  const filters = useMemo<LibraryFilters>(
    () => ({
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      sort,
      order,
    }),
    [tag, hasQuery, debouncedQuery, sort, order],
  );

  const libraryQuery = useLibraryList(filters, tag === undefined && !hasQuery);
  const flatQuery = useMediaList(
    {
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      sort,
      order,
      onlyContainers: hasQuery ? undefined : true,
    },
    tag !== undefined || hasQuery,
  );
  const mediaQuery = tag !== undefined || hasQuery ? flatQuery : libraryQuery;

  const totalLabel = TEXTS.library.titlesCount(mediaQuery.total);

  const handleRefresh = () => Promise.all([mediaQuery.refetch(), tagsQuery.refetch()]);

  const renderItem = useCallback(
    (item: MediaSummary) => <SeriesCard item={item} width={layout.cardWidth} onPress={openMedia} />,
    [layout.cardWidth, openMedia],
  );

  const header = (
    <MediaBrowseHeader
      title={TEXTS.library.title}
      titleAccessory={
        mediaQuery.total > 0 ? (
          <Text className="text-xs text-neutral-500 dark:text-neutral-400">{totalLabel}</Text>
        ) : null
      }
      titleRight={
        mediaQuery.isFetching && !mediaQuery.isFetchingNextPage ? (
          <ActivityIndicator size="small" color={COLORS.accent} />
        ) : null
      }
      searchPlaceholder={TEXTS.library.searchPlaceholder}
      searchText={searchText}
      onChangeSearchText={setSearchText}
      tags={tagsQuery.items}
      selectedTag={tag}
      onSelectTag={setTag}
      padded={false}
    >
      <LibrarySortControls
        sort={sort}
        order={order}
        onChangeSort={setSort}
        onToggleOrder={toggleOrder}
      />
    </MediaBrowseHeader>
  );

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <MediaGrid
        items={mediaQuery.items}
        layout={layout}
        renderItem={renderItem}
        header={header}
        empty={
          <MediaGridEmpty
            isLoading={mediaQuery.isLoading}
            isError={mediaQuery.isError}
            error={mediaQuery.error}
            hasActiveFilters={hasActiveFilters}
            onRetry={() => {
              void mediaQuery.refetch();
            }}
            onClearFilters={clearFilters}
            layout={layout}
            emptyTitle={TEXTS.library.emptyTitle}
            emptyDescription={TEXTS.library.emptyDescription}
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
