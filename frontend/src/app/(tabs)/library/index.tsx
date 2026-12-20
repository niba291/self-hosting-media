import { useCallback, useMemo } from "react";
import { useRouter } from "expo-router";
import { ActivityIndicator, Text } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { MediaBrowseHeader } from "@/components/media/media-browse-header";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { SeriesCard } from "@/components/media/series-card";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useLibraryList, useMediaList } from "@/hooks/use-media";
import { useSortOrder } from "@/hooks/use-sort-order";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { LibraryFilters, MediaSummary } from "@/interfaces";
import { libraryDetailHref } from "@/utils/media";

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
  const router = useRouter();
  const { order, toggleOrder } = useSortOrder("desc");

  const filters = useMemo<LibraryFilters>(
    () => ({
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      sort: "lastWatched",
      order,
    }),
    [tag, hasQuery, debouncedQuery, order],
  );

  const libraryQuery = useLibraryList(filters, tag === undefined && !hasQuery);
  const flatQuery = useMediaList(
    {
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      sort: "lastWatched",
      order,
      onlyContainers: hasQuery ? undefined : true,
    },
    tag !== undefined || hasQuery,
  );
  const mediaQuery = tag !== undefined || hasQuery ? flatQuery : libraryQuery;

  const totalLabel = TEXTS.library.titlesCount(mediaQuery.total);

  const handleRefresh = () => Promise.all([mediaQuery.refetch(), tagsQuery.refetch()]);

  const openItem = useCallback(
    (item: MediaSummary) => {
      if (item.isContainer) {
        router.push(libraryDetailHref(item.id));
        return;
      }
      openMedia(item);
    },
    [openMedia, router],
  );

  const renderItem = useCallback(
    (item: MediaSummary) => <SeriesCard item={item} width={layout.cardWidth} onPress={openItem} />,
    [layout.cardWidth, openItem],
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
      sort={{ order, onToggleOrder: toggleOrder }}
      searchPlaceholder={TEXTS.library.searchPlaceholder}
      searchText={searchText}
      onChangeSearchText={setSearchText}
      tags={tagsQuery.items}
      selectedTag={tag}
      onSelectTag={setTag}
      padded={false}
    />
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
