import { useCallback, useMemo, useState } from "react";
import { ActivityIndicator, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { useRouter } from "expo-router";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { SeriesCard } from "@/components/media/series-card";
import { TagChips } from "@/components/media/tag-chips";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useLibraryList, useMediaList } from "@/hooks/use-media";
import { useSearchQuery } from "@/hooks/use-search-query";
import { useTags } from "@/hooks/use-tags";
import type { LibraryFilters, MediaSummary } from "@/interfaces";
import { mediaHref } from "@/utils/media";

const GRID_GAP = 12;
const GRID_PADDING = 16;
const columnsForWidth = (width: number) => (width < 768 ? 2 : 3);

export default function LibraryScreen() {
  const { columns, cardWidth } = useGridLayout({
    gap: GRID_GAP,
    padding: GRID_PADDING,
    columnsForWidth,
  });
  const { searchText, setSearchText, query: debouncedQuery, clear: clearSearch } = useSearchQuery();
  const [tag, setTag] = useState<string | undefined>(undefined);

  const router = useRouter();

  const hasQuery = debouncedQuery.length > 0;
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
  const tagsQuery = useTags();

  const hasActiveFilters = tag !== undefined || debouncedQuery.length > 0;
  const totalLabel = TEXTS.library.titlesCount(mediaQuery.total);

  const handleRefresh = () => Promise.all([mediaQuery.refetch(), tagsQuery.refetch()]);

  const openMedia = useCallback(
    (item: MediaSummary) => {
      router.push(mediaHref(item));
    },
    [router],
  );

  const renderItem = useCallback(
    (item: MediaSummary) => <SeriesCard item={item} width={cardWidth} onPress={openMedia} />,
    [cardWidth, openMedia],
  );

  const clearFilters = () => {
    setTag(undefined);
    clearSearch();
  };

  const header = (
    <View className="gap-3 pb-1">
      <View className="flex-row items-center justify-between gap-2">
        <View className="flex-row items-center gap-2 pt-4">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{TEXTS.library.title}</Text>
          {mediaQuery.total > 0 ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">{totalLabel}</Text>
          ) : null}
        </View>
        <View className="flex-row items-center gap-3">
          {mediaQuery.isFetching && !mediaQuery.isFetchingNextPage ? (
            <ActivityIndicator size="small" color="#3b82f6" />
          ) : null}
        </View>
      </View>

      <Input
        placeholder={TEXTS.library.searchPlaceholder}
        value={searchText}
        onChangeText={setSearchText}
        autoCapitalize="none"
        autoCorrect={false}
        returnKeyType="search"
      />

      <TagChips tags={tagsQuery.items} selected={tag} onSelect={setTag} />
    </View>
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
