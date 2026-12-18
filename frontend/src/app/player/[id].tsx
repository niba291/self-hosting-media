import { Redirect, Stack, router, useLocalSearchParams, useIsFocused } from "expo-router";
import { StatusBar } from "expo-status-bar";
import { useState, useRef, useMemo, useEffect, useCallback, type ReactNode } from "react";
import * as ScreenOrientation from "expo-screen-orientation";
import {
  ActivityIndicator,
  Platform,
  Pressable,
  Text,
  useWindowDimensions,
  View,
  type LayoutChangeEvent,
} from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { Image } from "expo-image";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { MediaPlayer } from "@/components/player/media-player";
import { PlayerSequence } from "@/components/player/player-sequence";
import type { PlayerSequenceHandle } from "@/components/player/player-sequence-types";
import { Button } from "@/components/ui/button";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useContinueWatching, useLibraryDetail, useMediaList } from "@/hooks/use-media";
import { usePatchWatchState } from "@/hooks/use-watch-state";
import type { MediaSummary, WatchState, WatchStatePatch, WatchStatus } from "@/utils/api";
import { errorMessage } from "@/utils/errors";
import { formatDuration, formatYear } from "@/utils/format";
import { containerHref, parseMediaId } from "@/utils/media";
import { absoluteMediaUrl } from "@/utils/api";

interface PlayerStatusScreenProps {
  title: string;
  description?: string;
  action?: ReactNode;
  loading?: boolean;
  onClose: () => void;
}

function PlayerStatusScreen({ title, description, action, loading = false, onClose }: PlayerStatusScreenProps) {
  const insets = useSafeAreaInsets();

  return (
    <View className="flex-1 items-center justify-center gap-3 bg-black px-6">
      <StatusBar hidden />
      {loading ? <ActivityIndicator size="large" color="#ffffff" /> : null}
      <Text className="text-center text-lg font-semibold text-white">{title}</Text>
      {description ? <Text className="text-center text-sm text-neutral-300">{description}</Text> : null}
      {action ? <View className="mt-2">{action}</View> : null}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.exitFullscreen}
        onPress={onClose}
        className="absolute left-4 h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
        style={{ top: insets.top + 8 }}
      >
        <Icon name="arrow-left" size={26} color="#ffffff" />
      </Pressable>
    </View>
  );
}

interface PlayerPageProps {
  item: MediaSummary;
  isActive: boolean;
  showPoster: boolean;
  isFocused: boolean;
  isLandscape: boolean;
  viewportWidth: number;
  viewportHeight: number;
  sequenceLength: number;
  onEnded: () => boolean;
  onPrev: () => void;
  onNext: () => void;
  onClose: () => void;
  onScrubChange: (scrubbing: boolean) => void;
  onRotate: () => void;
}

function PlayerPage(props: PlayerPageProps) {
  const { item, isActive, showPoster } = props;

  if (!isActive) {
    if (!showPoster) {
      return <View className="flex-1 bg-black" />;
    }
    const poster = absoluteMediaUrl(item.posterUrl) ?? absoluteMediaUrl(item.thumbnailUrl);
    return (
      <View className="flex-1 bg-black">
        {poster ? (
          <Image
            source={{ uri: poster }}
            style={{ width: "100%", height: "100%" }}
            contentFit="cover"
          />
        ) : null}
      </View>
    );
  }

  return <ActivePlayerPage {...props} />;
}

function ActivePlayerPage({
  item,
  isFocused,
  isLandscape,
  viewportWidth,
  viewportHeight,
  sequenceLength,
  onEnded,
  onPrev,
  onNext,
  onClose,
  onScrubChange,
  onRotate,
}: PlayerPageProps) {
  const patchMutation = usePatchWatchState(item.id);
  const [pendingAction, setPendingAction] = useState<string | null>(null);
  const [statusOverride, setStatusOverride] = useState<{ watchStatus: WatchStatus; value: WatchStatus } | null>(
    null,
  );
  const [favoriteOverride, setFavoriteOverride] = useState<{ favorite: boolean; value: boolean } | null>(null);
  const status =
    statusOverride && statusOverride.watchStatus === item.watchStatus
      ? statusOverride.value
      : item.watchStatus;
  const baseFavorite = Boolean(item.favorite);
  const favorite = favoriteOverride && favoriteOverride.favorite === baseFavorite ? favoriteOverride.value : baseFavorite;

  const watchState: WatchState = {
    status,
    positionSecs: item.durationSecs && item.progressPct > 0 ? item.durationSecs * (item.progressPct / 100) : 0,
    durationSecs: item.durationSecs,
    favorite,
    updatedAt: "",
  };

  const handlePatch = (action: string, body: WatchStatePatch) => {
    setPendingAction(action);
    if (body.status !== undefined) {
      setStatusOverride({ watchStatus: item.watchStatus, value: body.status });
    }
    if (body.favorite !== undefined) {
      setFavoriteOverride({ favorite: baseFavorite, value: body.favorite });
    }
    patchMutation.mutate(body, {
      onError: () => {
        setStatusOverride(null);
        setFavoriteOverride(null);
      },
      onSettled: () => setPendingAction(null),
    });
  };
  const metaParts = [
    item.year !== null ? formatYear(item.year) : null,
    item.durationSecs !== null ? formatDuration(item.durationSecs) : null,
    status !== "none" ? TEXTS.watchStatus[status] : null,
  ].filter((value): value is string => value !== null);

  if (!item.available) {
    return (
      <PlayerStatusScreen
        title={TEXTS.common.unavailable}
        description={`${item.title}. ${TEXTS.detail.unavailableDescription}`}
        onClose={onClose}
      />
    );
  }

  return (
    <View className="flex-1 bg-black">
      <MediaPlayer
        id={item.id}
        watchState={watchState}
        knownDurationSecs={item.durationSecs}
        title={item.title}
        autoPlay={isFocused}
        isLandscape={isLandscape}
        viewportWidth={viewportWidth}
        viewportHeight={viewportHeight}
        onRotate={onRotate}
        onClose={onClose}
        onEnded={onEnded}
        onScrubChange={onScrubChange}
        overlay={
          <View className="gap-2">
            {metaParts.length > 0 ? (
              <Text
                className="text-xs font-medium text-white/85"
                style={{
                  textShadowColor: "rgba(0,0,0,0.6)",
                  textShadowOffset: { width: 0, height: 1 },
                  textShadowRadius: 4,
                }}
              >
                {metaParts.join(" · ")}
              </Text>
            ) : null}
            <View className="flex-row items-center gap-4">
              <MediaActionButtons
                status={status}
                favorite={favorite}
                pendingAction={pendingAction}
                disabled={patchMutation.isPending}
                layout="horizontal"
                variant="overlay"
                onPatch={handlePatch}
              />
              {sequenceLength > 1 ? (
                <View className="flex-row items-center gap-2">
                  <Pressable
                    accessibilityRole="button"
                    accessibilityLabel={TEXTS.player.previousVideo}
                    onPress={onPrev}
                    className="h-10 w-10 items-center justify-center rounded-full"
                  >
                    <Icon name="chevron-left" size={22} color="#ffffff" />
                  </Pressable>
                  <Pressable
                    accessibilityRole="button"
                    accessibilityLabel={TEXTS.player.nextVideo}
                    onPress={onNext}
                    className="h-10 w-10 items-center justify-center rounded-full"
                  >
                    <Icon name="chevron-right" size={22} color="#ffffff" />
                  </Pressable>
                </View>
              ) : null}
            </View>
            {patchMutation.isError ? (
              <Text className="text-xs font-medium text-red-300">{TEXTS.detail.saveError}</Text>
            ) : null}
          </View>
        }
      />
    </View>
  );
}

interface PlayerContentProps {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
}

function PlayerContent({ numericId, source, tag, q }: PlayerContentProps) {
  const isFocused = useIsFocused();
  const { width: windowWidth, height: windowHeight } = useWindowDimensions();
  const [viewport, setViewport] = useState({ width: windowWidth, height: windowHeight });
  const detailQuery = useLibraryDetail(numericId);
  const detail = detailQuery.data;
  const parentId = detail?.parentId ?? null;
  const parentQuery = useLibraryDetail(parentId);
  const isFavoritesSource = source === "favorites";
  const isHomeSource = source === "home";
  const isContinueSource = source === "continue";
  const isSourceActive = isFavoritesSource || isHomeSource || isContinueSource;
  const favoritesQuery = useMediaList(
    { tag, q, favorite: true, includeContainers: false },
    isFavoritesSource,
  );
  const homeQuery = useMediaList({ tag, q, includeContainers: false }, isHomeSource);
  const continueQuery = useContinueWatching(isContinueSource);
  const isSourceLoading = isFavoritesSource
    ? favoritesQuery.isLoading
    : isHomeSource
      ? homeQuery.isLoading
      : isContinueSource
        ? continueQuery.isLoading
        : false;

  const sourceItems = useMemo<MediaSummary[]>(() => {
    const items = isFavoritesSource
      ? favoritesQuery.items
      : isHomeSource
        ? homeQuery.items
        : isContinueSource
          ? continueQuery.items.map((entry) => entry.media)
          : [];
    return items
      .filter((item) => !item.isContainer)
      .map((item) => (isFavoritesSource ? { ...item, favorite: true } : item));
  }, [
    isFavoritesSource,
    isHomeSource,
    isContinueSource,
    favoritesQuery.items,
    homeQuery.items,
    continueQuery.items,
  ]);

  const [scrolledIndex, setScrolledIndex] = useState<number | null>(null);
  const [isScrubbing, setIsScrubbing] = useState(false);
  const sequenceRef = useRef<PlayerSequenceHandle>(null);
  const viewportWidth = viewport.width;
  const viewportHeight = viewport.height;
  const isLandscape = viewportWidth > viewportHeight;

  const handleManualRotate = useCallback(() => {
    if (Platform.OS === "web") {
      return;
    }
    void ScreenOrientation.lockAsync(
      !isLandscape
        ? ScreenOrientation.OrientationLock.LANDSCAPE
        : ScreenOrientation.OrientationLock.PORTRAIT_UP,
    ).catch(() => undefined);
  }, [isLandscape]);

  const sequence: MediaSummary[] = useMemo(() => {
    if (!detail) {
      return [];
    }
    const favorite = detail.watchState?.favorite ?? detail.favorite;
    const status = detail.watchState?.status ?? detail.watchStatus;
    const applyDetail = (items: MediaSummary[]) =>
      items.map((item) =>
        item.id === detail.id
          ? { ...item, favorite: Boolean(favorite), watchStatus: status }
          : item,
      );
    if (isSourceActive) {
      if (isSourceLoading && sourceItems.length === 0) {
        return [];
      }
      if (sourceItems.some((item) => item.id === detail.id)) {
        return applyDetail(sourceItems);
      }
      return applyDetail([detail]);
    }
    const parent = parentQuery.data;
    const base =
      detail.parentId !== null && parent && parent.episodes.length > 0 ? parent.episodes : [detail];
    return applyDetail(base);
  }, [
    detail,
    parentQuery.data,
    sourceItems,
    isSourceActive,
    isSourceLoading,
  ]);

  const initialIndex = useMemo(() => {
    if (sequence.length === 0) {
      return 0;
    }
    const idx = sequence.findIndex((item) => item.id === numericId);
    return idx >= 0 ? idx : 0;
  }, [sequence, numericId]);

  const activeIndex = scrolledIndex ?? initialIndex;

  const goBack = () => {
    if (router.canGoBack()) {
      router.back();
      return;
    }
    router.replace("/");
  };

  if (numericId === null) {
    return (
      <PlayerStatusScreen
        title={TEXTS.detail.invalidLinkTitle}
        description={TEXTS.detail.invalidLinkDescription}
        onClose={goBack}
      />
    );
  }

  if (detailQuery.isError) {
    return (
      <PlayerStatusScreen
        title={TEXTS.detail.loadErrorTitle}
        description={errorMessage(detailQuery.error, TEXTS.common.backendUnavailable)}
        onClose={goBack}
        action={
          <View className="flex-row gap-2">
            <Button
              onPress={() => {
                void detailQuery.refetch();
              }}
              loading={detailQuery.isFetching}
              disabled={detailQuery.isFetching}
            >
              {TEXTS.common.retry}
            </Button>
            <Button variant="secondary" onPress={goBack}>
              {TEXTS.common.back}
            </Button>
          </View>
        }
      />
    );
  }

  if (
    !detail ||
    sequence.length === 0 ||
    (detail.parentId !== null && parentQuery.isLoading && !parentQuery.data)
  ) {
    return <PlayerStatusScreen title={TEXTS.player.loadingVideo} loading onClose={goBack} />;
  }

  if (detail.isContainer) {
    return <Redirect href={containerHref(detail.id)} />;
  }

  if (!detail.available) {
    return (
      <PlayerStatusScreen
        title={TEXTS.common.unavailable}
        description={`${detail.title}. ${TEXTS.detail.unavailableDescription}`}
        onClose={goBack}
      />
    );
  }

  const goToIndex = (index: number) => {
    if (sequence.length === 0) {
      return;
    }
    const safe = (index + sequence.length) % sequence.length;
    setScrolledIndex((prev) => (prev === safe ? prev : safe));
    sequenceRef.current?.setPage(safe, Math.abs(safe - activeIndex) <= 1);
  };

  const handleEnded = (index: number) => {
    if (sequence.length <= 1) {
      return false;
    }
    goToIndex(index + 1);
    return true;
  };

  const handleIndexChange = (index: number) => {
    const safe = Math.min(Math.max(index, 0), sequence.length - 1);
    setScrolledIndex((prev) => (prev === safe ? prev : safe));
  };

  const handleLayout = (event: LayoutChangeEvent) => {
    const { width, height } = event.nativeEvent.layout;
    if (width <= 0 || height <= 0) {
      return;
    }
    setViewport((prev) =>
      Math.abs(prev.width - width) <= 1 && Math.abs(prev.height - height) <= 1
        ? prev
        : { width, height },
    );
  };

  return (
    <View className="flex-1 bg-black" onLayout={handleLayout}>
      <StatusBar hidden />
      <PlayerSequence
        ref={sequenceRef}
        items={sequence}
        initialIndex={initialIndex}
        scrollEnabled={!isScrubbing}
        onIndexChange={handleIndexChange}
        renderPage={(index) => {
          const item = sequence[index];
          if (!item) {
            return null;
          }
          return (
            <PlayerPage
              key={item.id}
              item={item}
              isActive={index === activeIndex}
              showPoster={Math.abs(index - activeIndex) <= 1}
              isFocused={isFocused}
              isLandscape={isLandscape}
              viewportWidth={viewportWidth}
              viewportHeight={viewportHeight}
              sequenceLength={sequence.length}
              onEnded={() => handleEnded(index)}
              onPrev={() => goToIndex(index - 1)}
              onNext={() => goToIndex(index + 1)}
              onClose={goBack}
              onScrubChange={setIsScrubbing}
              onRotate={handleManualRotate}
            />
          );
        }}
      />
    </View>
  );
}

export default function PlayerScreen() {
  const params = useLocalSearchParams<{
    id: string | string[];
    source?: string | string[];
    tag?: string | string[];
    q?: string | string[];
  }>();
  const numericId = parseMediaId(params.id);
  const source = Array.isArray(params.source) ? params.source[0] : params.source;
  const tag = Array.isArray(params.tag) ? params.tag[0] : params.tag;
  const q = Array.isArray(params.q) ? params.q[0] : params.q;

  useEffect(() => {
    return () => {
      if (Platform.OS === "web") {
        return;
      }
      void ScreenOrientation.lockAsync(ScreenOrientation.OrientationLock.PORTRAIT_UP).catch(
        () => undefined,
      );
    };
  }, []);

  return (
    <>
      <Stack.Screen options={{ animation: "fade" }} />
      <PlayerContent
        key={numericId ?? "invalid"}
        numericId={numericId}
        source={source}
        tag={tag}
        q={q}
      />
    </>
  );
}
