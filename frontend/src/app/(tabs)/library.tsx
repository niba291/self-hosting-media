import { useCallback, useMemo } from "react";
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
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { LibraryFilters, MediaSummary } from "@/interfaces";

const GRID_GAP = 12;
const GRID_PADDING = 16;
const columnsForWidth = (width: number) => (width < 768 ? 2 : 3);

export default function LibraryScreen() {
  const { columns, cardWidth } = useGridLayout({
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

  const filters = useMemo<LibraryFilters>(
    () => ({
      tag,
      q: hasQuery ? debouncedQuery : undefined,
    }),
    [tag, hasQuery, debouncedQuery],
  );

  const libraryQuery = useLibraryList(filters, tag === undefined && !hasQuery);
  const flatQuery = useMediaList(
    {
      tag,
      onlyContainers: hasQuery ? undefined : true,
      q: hasQuery ? debouncedQuery : undefined,
    },
    tag !== undefined || hasQuery,
  );
  const mediaQuery = tag !== undefined || hasQuery ? flatQuery : libraryQuery;

  const totalLabel = TEXTS.library.titlesCount(mediaQuery.total);

  const handleRefresh = () => Promise.all([mediaQuery.refetch(), tagsQuery.refetch()]);

  const renderItem = useCallback(
    (item: MediaSummary) => <SeriesCard item={item} width={cardWidth} onPress={openMedia} />,
    [cardWidth, openMedia],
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
    />
  );

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <MediaGrid
        items={mediaQuery.items}
        columns={columns}
        cardWidth={cardWidth}
        gap={GRID_GAP}
        paddingHorizontal={GRID_PADDING}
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
            columns={columns}
            cardWidth={cardWidth}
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
