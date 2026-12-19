import { useCallback, useState } from "react";
import { useRouter } from "expo-router";
import { Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { ContinueWatchingRow } from "@/components/media/continue-watching-row";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { PosterCard } from "@/components/media/poster-card";
import { TagChips } from "@/components/media/tag-chips";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useContinueWatching, useMediaList } from "@/hooks/use-media";
import { useSearchQuery } from "@/hooks/use-search-query";
import { useTags } from "@/hooks/use-tags";
import type { MediaSummary } from "@/interfaces";
import { mediaHref, playerHref } from "@/utils/media";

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
  const [tag, setTag] = useState<string | undefined>(undefined);
  const { searchText, setSearchText, query: debouncedQuery, clear: clearSearch } = useSearchQuery();

  const hasQuery = debouncedQuery.length > 0;
  const hasActiveFilters = tag !== undefined || hasQuery;

  const mediaQuery = useMediaList({
    tag,
    q: hasQuery ? debouncedQuery : undefined,
    includeContainers: false,
  });
  const tagsQuery = useTags();
  const continueQuery = useContinueWatching();

  const openMedia = useCallback(
    (item: MediaSummary) => {
      router.push(
        mediaHref(item, {
          source: "home",
          tag,
          q: hasQuery ? debouncedQuery : undefined,
        }),
      );
    },
    [router, tag, hasQuery, debouncedQuery],
  );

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

  const clearFilters = () => {
    setTag(undefined);
    clearSearch();
  };

  const handleRefresh = () =>
    Promise.all([mediaQuery.refetch(), tagsQuery.refetch(), continueQuery.refetch()]);

  const header = (
    <View className="gap-3 px-4 pb-1 pt-4">
      <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{TEXTS.home.title}</Text>
      {continueQuery.items.length > 0 ? (
        <ContinueWatchingRow items={continueQuery.items} onPressItem={openPlayer} />
      ) : null}
      <Input
        placeholder={TEXTS.home.searchPlaceholder}
        value={searchText}
        onChangeText={setSearchText}
        autoCapitalize="none"
        autoCorrect={false}
        returnKeyType="search"
      />
      <TagChips tags={tagsQuery.items} selected={tag} onSelect={setTag} />
      <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">
        {TEXTS.home.latestTitle}
      </Text>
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
