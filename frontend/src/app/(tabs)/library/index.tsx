import { useCallback, useMemo, useState } from "react";
import { useRouter } from "expo-router";
import { ActivityIndicator, Text, View } from "react-native";
import { DetailBanner } from "@/components/media/detail-banner";
import { MediaQueryGrid } from "@/components/media/media-query-grid";
import { SearchSortBar } from "@/components/media/search-sort-bar";
import { SeriesCard } from "@/components/media/series-card";
import { TagFilterDialog } from "@/components/media/tag-filter-dialog";
import { Badge } from "@/components/ui/badge";
import { LIBRARY_GRID } from "@/config/grid";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useLibraryList, useMediaList } from "@/hooks/use-media";
import { useSortOrder } from "@/hooks/use-sort-order";
import { useTheme } from "@/hooks/use-theme";
import { useMediaBrowse } from "@/hooks/use-media-browse";
import type { LibraryFilters, MediaSummary } from "@/interfaces";
import { bannerUri, libraryDetailHref, posterUri } from "@/utils/media";

export default function LibraryScreen() {
  const { layout } = useGridLayout(LIBRARY_GRID);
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
  const { background, accent } = useTheme();
  const { order, toggleOrder } = useSortOrder("desc");
  const [tagsDialogVisible, setTagsDialogVisible] = useState(false);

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
      <View style={{ marginHorizontal: -LIBRARY_GRID.padding }}>
        <DetailBanner
          key={featured?.id ?? "empty"}
          bannerUri={featured ? bannerUri(featured) : null}
          fallbackUri={featured ? posterUri(featured) : null}
          title={TEXTS.library.title}
          fadeColor={background}
        />
      </View>

      <View className="gap-2 pt-3">
        <View className="flex-row items-center justify-between gap-2">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">
            {TEXTS.library.title}
          </Text>
          {isRefreshing ? <ActivityIndicator size="small" color={accent} /> : null}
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
          tagsActive={tag !== undefined}
          onOpenTags={() => setTagsDialogVisible(true)}
          tagsA11yLabel={
            tag !== undefined ? TEXTS.library.tagsFilterActiveA11y(tag) : undefined
          }
        />
      </View>
    </View>
  );

  return (
    <>
      <MediaQueryGrid
        query={mediaQuery}
        layout={layout}
        renderItem={renderItem}
        header={header}
        emptyTitle={TEXTS.library.emptyTitle}
        emptyDescription={TEXTS.library.emptyDescription}
        hasActiveFilters={hasActiveFilters}
        onClearFilters={clearFilters}
        onRefresh={handleRefresh}
        edges={["bottom"]}
      />
      <TagFilterDialog
        visible={tagsDialogVisible}
        tags={tagsQuery.items}
        selected={tag}
        onSelect={setTag}
        onClose={() => setTagsDialogVisible(false)}
      />
    </>
  );
}
