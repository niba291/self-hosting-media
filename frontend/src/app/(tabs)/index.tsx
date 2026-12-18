import { useCallback, useEffect, useState } from "react";
import { useRouter } from "expo-router";
import { Text, View, useWindowDimensions } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { ContinueWatchingRow } from "@/components/media/continue-watching-row";
import { MediaGrid } from "@/components/media/media-grid";
import { PosterCard } from "@/components/media/poster-card";
import { PosterGridSkeleton } from "@/components/media/poster-grid-skeleton";
import { TagChips } from "@/components/media/tag-chips";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { useContinueWatching, useMediaList } from "@/hooks/use-media";
import { useTags } from "@/hooks/use-tags";
import type { MediaSummary } from "@/utils/api";
import { errorMessage } from "@/utils/errors";
import { mediaHref, playerHref } from "@/utils/media";

const GRID_GAP = 0;
const GRID_PADDING = 0;
const SEARCH_DEBOUNCE_MS = 300;

export default function HomeScreen() {
  const { width } = useWindowDimensions();
  const columns = width < 500 ? 2 : width < 800 ? 3 : 5;
  const cardWidth = Math.max(0, Math.floor((width - GRID_PADDING * 2 - GRID_GAP * (columns - 1)) / columns));
  const router = useRouter();
  const [tag, setTag] = useState<string | undefined>(undefined);
  const [searchText, setSearchText] = useState("");
  const [debouncedQuery, setDebouncedQuery] = useState("");

  useEffect(() => {
    const timer = setTimeout(() => {
      setDebouncedQuery(searchText.trim());
    }, SEARCH_DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [searchText]);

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
    (item: MediaSummary) => (
      <PosterCard item={item} width={cardWidth} onPress={openMedia} />
    ),
    [cardWidth, openMedia],
  );

  const clearFilters = () => {
    setTag(undefined);
    setSearchText("");
    setDebouncedQuery("");
  };

  const handleRefresh = () =>
    Promise.all([mediaQuery.refetch(), tagsQuery.refetch(), continueQuery.refetch()]);

  const loadErrorMessage = errorMessage(mediaQuery.error, TEXTS.common.backendUnavailable);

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

  const emptyComponent = mediaQuery.isLoading ? (
    <PosterGridSkeleton columns={columns} cardWidth={cardWidth} />
  ) : mediaQuery.isError ? (
    <EmptyState
      className="mx-4"
      title={TEXTS.library.loadErrorTitle}
      description={loadErrorMessage}
      action={
        <Button
          onPress={() => {
            void mediaQuery.refetch();
          }}
        >
          {TEXTS.common.retry}
        </Button>
      }
    />
  ) : hasActiveFilters ? (
    <EmptyState
      className="mx-4"
      title={TEXTS.library.emptyFilteredTitle}
      description={TEXTS.library.emptyFilteredDescription}
      action={
        <Button variant="secondary" onPress={clearFilters}>
          {TEXTS.library.clearFilters}
        </Button>
      }
    />
  ) : (
    <EmptyState
      className="mx-4"
      title={TEXTS.library.emptyTitle}
      description={TEXTS.library.emptyDescription}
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
        empty={emptyComponent}
        hasNextPage={mediaQuery.hasNextPage}
        isFetchingNextPage={mediaQuery.isFetchingNextPage}
        fetchNextPage={mediaQuery.fetchNextPage}
        onRefresh={handleRefresh}
      />
    </SafeAreaView>
  );
}
