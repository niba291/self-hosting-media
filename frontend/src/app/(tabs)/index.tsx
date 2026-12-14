import { router } from "expo-router";
import { useEffect, useMemo, useState } from "react";
import {
  ActivityIndicator,
  FlatList,
  Pressable,
  RefreshControl,
  Text,
  useWindowDimensions,
  View,
} from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { ContinueWatchingRow } from "@/components/media/continue-watching-row";
import { KindChips } from "@/components/media/kind-chips";
import { PosterCard } from "@/components/media/poster-card";
import { PosterGridSkeleton } from "@/components/media/poster-grid-skeleton";
import { TagChips } from "@/components/media/tag-chips";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { AnimatedScreen } from "@/components/ui/animated-screen";
import { useHorizontalTabSwipe } from "@/hooks/use-tab-swipe";
import { Icon } from "@/components/ui/icon";
import { useContinueWatching, useMediaList, useScan, type MediaFilters } from "@/hooks/use-media";
import { useTags } from "@/hooks/use-tags";
import { ApiError, type MediaKind } from "@/utils/api";

const GRID_GAP = 12;
const GRID_PADDING = 16;
const SEARCH_DEBOUNCE_MS = 300;

export default function LibraryScreen() {
  const { width } = useWindowDimensions();
  const columns = width < 500 ? 2 : width < 800 ? 3 : 5;
  const cardWidth = Math.max(0, Math.floor((width - GRID_PADDING * 2 - GRID_GAP * (columns - 1)) / columns));

  const [searchText, setSearchText] = useState("");
  const [debouncedQuery, setDebouncedQuery] = useState("");
  const [kind, setKind] = useState<MediaKind | undefined>(undefined);
  const [tag, setTag] = useState<string | undefined>(undefined);
  const [isRefreshing, setIsRefreshing] = useState(false);

  useEffect(() => {
    const timer = setTimeout(() => {
      setDebouncedQuery(searchText.trim());
    }, SEARCH_DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [searchText]);

  const filters = useMemo<MediaFilters>(
    () => ({
      kind,
      tag,
      q: debouncedQuery.length > 0 ? debouncedQuery : undefined,
      nsfw: "exclude",
    }),
    [kind, tag, debouncedQuery],
  );

  const mediaQuery = useMediaList(filters);
  const tagsQuery = useTags();
  const continueQuery = useContinueWatching();
  const scanMutation = useScan();
  const tabSwipe = useHorizontalTabSwipe();

  const hasActiveFilters = kind !== undefined || tag !== undefined || debouncedQuery.length > 0;
  const totalLabel = TEXTS.library.titlesCount(mediaQuery.total);
  const errorMessage =
    mediaQuery.error instanceof ApiError
      ? mediaQuery.error.message
      : TEXTS.common.backendUnavailable;

  const handleRefresh = async () => {
    setIsRefreshing(true);
    try {
      await Promise.all([mediaQuery.refetch(), tagsQuery.refetch(), continueQuery.refetch()]);
    } finally {
      setIsRefreshing(false);
    }
  };

  const handleEndReached = () => {
    if (mediaQuery.hasNextPage && !mediaQuery.isFetchingNextPage) {
      void mediaQuery.fetchNextPage();
    }
  };

  const openMedia = (id: number) => {
    router.push({ pathname: "/media/[id]", params: { id: String(id) } });
  };

  const clearFilters = () => {
    setKind(undefined);
    setTag(undefined);
    setSearchText("");
    setDebouncedQuery("");
  };

  const header = (
    <View className="gap-3 pb-1">
      <View className="flex-row items-center justify-between gap-2">
        <View className="flex-row items-center gap-2">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{TEXTS.library.title}</Text>
          {mediaQuery.total > 0 ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">{totalLabel}</Text>
          ) : null}
        </View>
        <View className="flex-row items-center gap-3">
          {mediaQuery.isFetching && !mediaQuery.isFetchingNextPage ? (
            <ActivityIndicator size="small" color="#3b82f6" />
          ) : null}
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={TEXTS.library.refreshA11y}
            onPress={() => {
              void handleRefresh();
            }}
            className="h-9 w-9 items-center justify-center rounded-full border border-neutral-300 active:bg-neutral-100 dark:border-neutral-700 dark:active:bg-neutral-800"
          >
            <Icon name="refresh" size={18} color="#737373" />
          </Pressable>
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

      <KindChips value={kind} onChange={setKind} />
      <TagChips tags={tagsQuery.items} selected={tag} onSelect={setTag} />

      {continueQuery.items.length > 0 ? (
        <ContinueWatchingRow items={continueQuery.items} onPressItem={openMedia} />
      ) : null}
    </View>
  );

  const emptyComponent = mediaQuery.isLoading ? (
    <PosterGridSkeleton columns={columns} cardWidth={cardWidth} />
  ) : mediaQuery.isError ? (
    <EmptyState
      title={TEXTS.library.loadErrorTitle}
      description={errorMessage}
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
      title={TEXTS.library.emptyTitle}
      description={TEXTS.library.emptyDescription}
      action={
        <View className="items-center gap-2">
          <Button
            onPress={() => {
              scanMutation.mutate(false);
            }}
            loading={scanMutation.isPending}
            disabled={scanMutation.isPending}
          >
            {scanMutation.isPending ? TEXTS.library.scanning : TEXTS.library.scanLibrary}
          </Button>
          {scanMutation.isError ? (
            <Text className="text-xs text-red-600 dark:text-red-400">{TEXTS.library.scanError}</Text>
          ) : null}
          {scanMutation.isSuccess ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">{TEXTS.library.scanDone}</Text>
          ) : null}
        </View>
      }
    />
  );

  const footerComponent = mediaQuery.isFetchingNextPage ? (
    <View className="items-center py-4">
      <ActivityIndicator color="#3b82f6" />
    </View>
  ) : undefined;

  return (
    <AnimatedScreen>
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]} {...tabSwipe}>
      <FlatList
        key={`grid-${columns}`}
        data={mediaQuery.items}
        keyExtractor={(item) => String(item.id)}
        numColumns={columns}
        renderItem={({ item }) => (
          <PosterCard item={item} width={cardWidth} onPress={() => openMedia(item.id)} />
        )}
        columnWrapperStyle={{ gap: GRID_GAP }}
        contentContainerStyle={{ paddingHorizontal: GRID_PADDING, paddingBottom: 120, gap: GRID_GAP }}
        ListHeaderComponent={header}
        ListEmptyComponent={emptyComponent}
        ListFooterComponent={footerComponent}
        onEndReached={handleEndReached}
        onEndReachedThreshold={0.6}
        keyboardShouldPersistTaps="handled"
        showsVerticalScrollIndicator={false}
        refreshControl={
          <RefreshControl
            refreshing={isRefreshing}
            onRefresh={() => {
              void handleRefresh();
            }}
            tintColor="#3b82f6"
            colors={["#3b82f6"]}
          />
        }
      />
      </SafeAreaView>
    </AnimatedScreen>
  );
}
