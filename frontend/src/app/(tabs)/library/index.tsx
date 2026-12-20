import { useCallback, useMemo } from "react";
import { useRouter } from "expo-router";
import { useColorScheme } from "nativewind";
import { ActivityIndicator, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { DetailBanner } from "@/components/media/detail-banner";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { SearchSortBar } from "@/components/media/search-sort-bar";
import { SeriesCard } from "@/components/media/series-card";
import { TagChips } from "@/components/media/tag-chips";
import { Badge } from "@/components/ui/badge";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useLibraryList, useMediaList } from "@/hooks/use-media";
import { useSortOrder } from "@/hooks/use-sort-order";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { LibraryFilters, MediaSummary } from "@/interfaces";
import { bannerUri, libraryDetailHref, posterUri } from "@/utils/media";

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
  const { colorScheme } = useColorScheme();
  const isDark = colorScheme === "dark";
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
  const featured = mediaQuery.items[0];
  const isRefreshing = mediaQuery.isFetching && !mediaQuery.isFetchingNextPage;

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
    <View>
      <View style={{ marginHorizontal: -GRID_PADDING }}>
        <DetailBanner
          key={featured?.id ?? "empty"}
          bannerUri={featured ? bannerUri(featured) : null}
          fallbackUri={featured ? posterUri(featured) : null}
          title={TEXTS.library.title}
          fadeColor={isDark ? "#0a0a0a" : "#fafafa"}
        />
      </View>

      <View className="gap-2 pt-3">
        <View className="flex-row items-center justify-between gap-2">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">
            {TEXTS.library.title}
          </Text>
          {isRefreshing ? <ActivityIndicator size="small" color={COLORS.accent} /> : null}
        </View>
        {mediaQuery.total > 0 ? (
          <View className="flex-row flex-wrap gap-1.5">
            <Badge label={totalLabel} />
          </View>
        ) : null}
      </View>

      <View className="gap-3 pt-4">
        <SearchSortBar
          placeholder={TEXTS.library.searchPlaceholder}
          search={searchText}
          onChangeSearch={setSearchText}
          order={order}
          onToggleOrder={toggleOrder}
        />
        <TagChips tags={tagsQuery.items} selected={tag} onSelect={setTag} />
      </View>
    </View>
  );

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["bottom"]}>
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
