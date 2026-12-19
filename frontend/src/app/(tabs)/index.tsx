import { useCallback } from "react";
import { useRouter } from "expo-router";
import { SafeAreaView } from "react-native-safe-area-context";
import { ContinueWatchingRow } from "@/components/media/continue-watching-row";
import { MediaBrowseHeader } from "@/components/media/media-browse-header";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { PosterCard } from "@/components/media/poster-card";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useContinueWatching, useMediaList } from "@/hooks/use-media";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { MediaSummary } from "@/interfaces";
import { playerHref } from "@/utils/media";

const GRID_GAP = 0;
const GRID_PADDING = 0;
const columnsForWidth = (width: number) => (width < 500 ? 2 : width < 800 ? 3 : 5);

export default function HomeScreen() {
  const { columns, cardWidth } = useGridLayout({
    gap: GRID_GAP,
    padding: GRID_PADDING,
    columnsForWidth,
  });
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
    (item: MediaSummary) => <PosterCard item={item} width={cardWidth} onPress={openMedia} />,
    [cardWidth, openMedia],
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
