import { router } from "expo-router";
import { useEffect, useMemo, useState } from "react";
import {
  ActivityIndicator,
  FlatList,
  Pressable,
  RefreshControl,
  Switch,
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
  const [includeNsfw, setIncludeNsfw] = useState(false);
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
      nsfw: includeNsfw ? "include" : "exclude",
    }),
    [kind, tag, debouncedQuery, includeNsfw],
  );

  const mediaQuery = useMediaList(filters);
  const tagsQuery = useTags();
  const continueQuery = useContinueWatching();
  const scanMutation = useScan();

  const hasActiveFilters = kind !== undefined || tag !== undefined || debouncedQuery.length > 0;
  const totalLabel = mediaQuery.total === 1 ? "1 título" : `${mediaQuery.total} títulos`;
  const errorMessage =
    mediaQuery.error instanceof ApiError
      ? mediaQuery.error.message
      : "Revisá que el backend esté disponible e intentá de nuevo.";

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
    setIncludeNsfw(false);
    setSearchText("");
    setDebouncedQuery("");
  };

  const header = (
    <View className="gap-3 pb-1">
      <View className="flex-row items-center justify-between gap-2">
        <View className="flex-row items-center gap-2">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">Biblioteca</Text>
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
            accessibilityLabel="Actualizar biblioteca"
            onPress={() => {
              void handleRefresh();
            }}
            className="h-9 w-9 items-center justify-center rounded-full border border-neutral-300 active:bg-neutral-100 dark:border-neutral-700 dark:active:bg-neutral-800"
          >
            <Text className="text-base text-neutral-700 dark:text-neutral-200">⟳</Text>
          </Pressable>
        </View>
      </View>

      <Input
        placeholder="Buscar títulos..."
        value={searchText}
        onChangeText={setSearchText}
        autoCapitalize="none"
        autoCorrect={false}
        returnKeyType="search"
      />

      <KindChips value={kind} onChange={setKind} />
      <TagChips tags={tagsQuery.items} selected={tag} onSelect={setTag} />

      <View className="flex-row items-center justify-between rounded-lg border border-neutral-200 bg-white px-3 py-2 dark:border-neutral-800 dark:bg-neutral-900">
        <Text className="text-sm font-medium text-neutral-700 dark:text-neutral-300">Mostrar NSFW</Text>
        <Switch
          value={includeNsfw}
          onValueChange={setIncludeNsfw}
          trackColor={{ false: "#d4d4d4", true: "#2563eb" }}
          thumbColor="#ffffff"
          accessibilityLabel="Mostrar contenido NSFW"
        />
      </View>

      {continueQuery.items.length > 0 ? (
        <ContinueWatchingRow items={continueQuery.items} onPressItem={openMedia} />
      ) : null}
    </View>
  );

  const emptyComponent = mediaQuery.isLoading ? (
    <PosterGridSkeleton columns={columns} cardWidth={cardWidth} />
  ) : mediaQuery.isError ? (
    <EmptyState
      title="No se pudo cargar la biblioteca"
      description={errorMessage}
      action={
        <Button
          onPress={() => {
            void mediaQuery.refetch();
          }}
        >
          Reintentar
        </Button>
      }
    />
  ) : hasActiveFilters ? (
    <EmptyState
      title="Sin resultados"
      description="Probá con otra búsqueda o quitá los filtros."
      action={
        <Button variant="secondary" onPress={clearFilters}>
          Limpiar filtros
        </Button>
      }
    />
  ) : (
    <EmptyState
      title="Todavía no hay contenido"
      description="Escaneá la biblioteca para que aparezcan tus películas y series."
      action={
        <View className="items-center gap-2">
          <Button
            onPress={() => {
              scanMutation.mutate(false);
            }}
            loading={scanMutation.isPending}
            disabled={scanMutation.isPending}
          >
            {scanMutation.isPending ? "Escaneando..." : "Escanear biblioteca"}
          </Button>
          {scanMutation.isError ? (
            <Text className="text-xs text-red-600 dark:text-red-400">No se pudo iniciar el escaneo.</Text>
          ) : null}
          {scanMutation.isSuccess ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">Escaneo completado.</Text>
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
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <FlatList
        key={`grid-${columns}`}
        data={mediaQuery.items}
        keyExtractor={(item) => String(item.id)}
        numColumns={columns}
        renderItem={({ item }) => (
          <PosterCard item={item} width={cardWidth} revealNsfw={includeNsfw} onPress={() => openMedia(item.id)} />
        )}
        columnWrapperStyle={{ gap: GRID_GAP }}
        contentContainerStyle={{ paddingHorizontal: GRID_PADDING, paddingBottom: 32, gap: GRID_GAP }}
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
  );
}
