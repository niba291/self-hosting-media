import { useRouter } from "expo-router";
import { useState } from "react";
import {
  ActivityIndicator,
  FlatList,
  RefreshControl,
  Text,
  View,
  useWindowDimensions,
} from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { AnimatedScreen } from "@/components/ui/animated-screen";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { ContinueWatchingRow } from "@/components/media/continue-watching-row";
import { PosterCard } from "@/components/media/poster-card";
import { TagChips } from "@/components/media/tag-chips";
import { PosterGridSkeleton } from "@/components/media/poster-grid-skeleton";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { useContinueWatching, useMediaList, useScan } from "@/hooks/use-media";
import { useTags } from "@/hooks/use-tags";
import { useHorizontalTabSwipe } from "@/hooks/use-tab-swipe";
import { ApiError } from "@/utils/api";

const GRID_GAP = 12;
const GRID_PADDING = 16;

export default function HomeScreen() {
  const { width } = useWindowDimensions();
  const columns = width < 500 ? 2 : width < 800 ? 3 : 5;
  const cardWidth = Math.max(0, Math.floor((width - GRID_PADDING * 2 - GRID_GAP * (columns - 1)) / columns));
  const router = useRouter();
  const { showNsfw } = useAppPreferences();
  const tabSwipe = useHorizontalTabSwipe();
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [tag, setTag] = useState<string | undefined>(undefined);

  const mediaQuery = useMediaList({ tag, nsfw: showNsfw ? "include" : "exclude" });
  const tagsQuery = useTags();
  const continueQuery = useContinueWatching();
  const scanMutation = useScan();

  const openMedia = (id: number) => {
    router.push({ pathname: "/media/[id]", params: { id: String(id) } });
  };

  const handleRefresh = async () => {
    setIsRefreshing(true);
    try {
      await Promise.all([mediaQuery.refetch(), tagsQuery.refetch(), continueQuery.refetch()]);
    } finally {
      setIsRefreshing(false);
    }
  };

  const errorMessage =
    mediaQuery.error instanceof ApiError ? mediaQuery.error.message : TEXTS.common.backendUnavailable;

  const header = (
    <View className="gap-3 pb-1">
      <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{TEXTS.home.title}</Text>
      {continueQuery.items.length > 0 ? (
        <ContinueWatchingRow items={continueQuery.items} onPressItem={openMedia} />
      ) : null}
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
  ) : tag !== undefined ? (
    <EmptyState
      title={TEXTS.library.emptyFilteredTitle}
      description={TEXTS.library.emptyFilteredDescription}
      action={
        <Button variant="secondary" onPress={() => setTag(undefined)}>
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
            <PosterCard item={item} width={cardWidth} revealNsfw={showNsfw} onPress={() => openMedia(item.id)} />
          )}
          columnWrapperStyle={{ gap: GRID_GAP }}
          contentContainerStyle={{ paddingHorizontal: GRID_PADDING, paddingBottom: 120, gap: GRID_GAP }}
          ListHeaderComponent={header}
          ListEmptyComponent={emptyComponent}
          ListFooterComponent={footerComponent}
          onEndReached={() => {
            if (mediaQuery.hasNextPage && !mediaQuery.isFetchingNextPage) {
              void mediaQuery.fetchNextPage();
            }
          }}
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
