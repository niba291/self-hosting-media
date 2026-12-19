import { useCallback, useState } from "react";
import { useRouter } from "expo-router";
import { Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import { PosterCard } from "@/components/media/poster-card";
import { TagChips } from "@/components/media/tag-chips";
import { Chip } from "@/components/ui/chip";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { useGridLayout } from "@/hooks/use-grid-layout";
import { useMediaList } from "@/hooks/use-media";
import { useSearchQuery } from "@/hooks/use-search-query";
import { useTags } from "@/hooks/use-tags";
import type { MediaSummary } from "@/interfaces";
import { mediaHref } from "@/utils/media";

const GRID_GAP = 0;
const GRID_PADDING = 0;
const columnsForWidth = (width: number) => (width < 500 ? 2 : width < 800 ? 3 : 5);

export default function FavoritesScreen() {
  const { columns, cardWidth } = useGridLayout({
    gap: GRID_GAP,
    padding: GRID_PADDING,
    columnsForWidth,
  });
  const router = useRouter();
  const [tab, setTab] = useState<"videos" | "containers">("videos");
  const [tag, setTag] = useState<string | undefined>(undefined);
  const { searchText, setSearchText, query: debouncedQuery, clear: clearSearch } = useSearchQuery();

  const hasQuery = debouncedQuery.length > 0;
  const hasActiveFilters = tag !== undefined || hasQuery;

  const isCollectionsTab = tab === "containers";

  const videosQuery = useMediaList(
    {
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      favorite: true,
      includeContainers: false,
    },
    !isCollectionsTab,
  );
  const collectionsQuery = useMediaList(
    {
      tag,
      q: hasQuery ? debouncedQuery : undefined,
      favorite: true,
      onlyContainers: true,
    },
    isCollectionsTab,
  );
  const mediaQuery = isCollectionsTab ? collectionsQuery : videosQuery;
  const tagsQuery = useTags(
    isCollectionsTab
      ? { favorite: true, onlyContainers: true }
      : { favorite: true, includeContainers: false },
  );

  const openMedia = useCallback(
    (item: MediaSummary) => {
      router.push(
        mediaHref(item, {
          source: "favorites",
          tag,
          q: hasQuery ? debouncedQuery : undefined,
        }),
      );
    },
    [router, tag, hasQuery, debouncedQuery],
  );

  const renderItem = useCallback(
    (item: MediaSummary) => (
      <PosterCard
        item={item}
        width={cardWidth}
        favorite
        showEpisodeCount={isCollectionsTab}
        onPress={openMedia}
      />
    ),
    [cardWidth, isCollectionsTab, openMedia],
  );

  const clearFilters = () => {
    setTag(undefined);
    clearSearch();
  };

  const handleRefresh = () => Promise.all([mediaQuery.refetch(), tagsQuery.refetch()]);

  const header = (
    <View className="gap-3 px-4 pb-1 pt-4">
      <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{TEXTS.favorites.title}</Text>
      <View className="flex-row gap-2">
        <Chip
          label={TEXTS.favorites.tabVideos}
          selected={!isCollectionsTab}
          onPress={() => setTab("videos")}
        />
        <Chip
          label={TEXTS.favorites.tabCollections}
          selected={isCollectionsTab}
          onPress={() => setTab("containers")}
        />
      </View>
      <Input
        placeholder={TEXTS.favorites.searchPlaceholder}
        value={searchText}
        onChangeText={setSearchText}
        autoCapitalize="none"
        autoCorrect={false}
        returnKeyType="search"
      />
      <TagChips tags={tagsQuery.items} selected={tag} onSelect={setTag} />
      <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">
        {isCollectionsTab ? TEXTS.favorites.collectionsListTitle : TEXTS.favorites.listTitle}
      </Text>
    </View>
  );

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <MediaGrid
        key={tab}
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
            emptyTitle={isCollectionsTab ? TEXTS.favorites.emptyCollectionsTitle : TEXTS.favorites.emptyTitle}
            emptyDescription={
              isCollectionsTab
                ? TEXTS.favorites.emptyCollectionsDescription
                : TEXTS.favorites.emptyDescription
            }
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
