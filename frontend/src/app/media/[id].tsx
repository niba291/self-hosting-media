import { Image } from "expo-image";
import { router, useLocalSearchParams } from "expo-router";
import { openBrowserAsync } from "expo-web-browser";
import { useColorScheme } from "nativewind";
import { useId, useMemo, useState } from "react";
import { ActivityIndicator, Pressable, ScrollView, Text, useWindowDimensions, View } from "react-native";
import { SafeAreaView, useSafeAreaInsets } from "react-native-safe-area-context";
import Svg, { Defs, LinearGradient, Rect, Stop } from "react-native-svg";
import { MediaPlayer } from "@/components/player/media-player";
import { PosterCard } from "@/components/media/poster-card";
import { Input } from "@/components/ui/input";
import { useAppPreferences } from "@/context/app-preferences";
import { AnimatedScreen } from "@/components/ui/animated-screen";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Chip } from "@/components/ui/chip";
import { EmptyState } from "@/components/ui/empty-state";
import { Icon } from "@/components/ui/icon";
import { Loading } from "@/components/ui/loading";
import { TEXTS } from "@/config/texts";
import { useLibraryDetail } from "@/hooks/use-media";
import { usePatchWatchState } from "@/hooks/use-watch-state";
import { useHorizontalTabSwipe } from "@/hooks/use-tab-swipe";
import {
  absoluteMediaUrl,
  mediaBannerUrl,
  mediaThumbnailUrl,
  type MediaSummary,
  type SeasonSummary,
  type WatchStatePatch,
} from "@/utils/api";
import { formatDuration, formatYear } from "@/utils/format";

function parseMediaId(raw: string | string[] | undefined): number | null {
  const value = Array.isArray(raw) ? raw[0] : raw;
  if (value === undefined || !/^[0-9]+$/.test(value.trim())) {
    return null;
  }
  const parsed = Number(value.trim());
  if (!Number.isSafeInteger(parsed) || parsed <= 0) {
    return null;
  }
  return parsed;
}

function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}

function Badge({ label }: { label: string }) {
  return (
    <View className="rounded-md bg-neutral-200 px-2 py-0.5 dark:bg-neutral-800">
      <Text className="text-xs font-semibold text-neutral-700 dark:text-neutral-200">{label}</Text>
    </View>
  );
}

interface DetailBannerProps {
  bannerUri: string | null;
  fallbackUri: string | null;
  title: string;
  fadeColor: string;
}

function DetailBanner({ bannerUri, fallbackUri, title, fadeColor }: DetailBannerProps) {
  const [useFallback, setUseFallback] = useState(false);
  const { height } = useWindowDimensions();
  const gradientId = useId().replace(/:/g, "");

  const uri = useFallback ? fallbackUri : bannerUri;
  const heroHeight = Math.round(height * 0.42);

  return (
    <View style={{ height: heroHeight }} className="w-full overflow-hidden bg-neutral-200 dark:bg-neutral-800">
      {uri !== null ? (
        <Image
          source={{ uri }}
          style={{ width: "100%", height: "100%" }}
          contentFit="cover"
          transition={200}
          recyclingKey={uri}
          accessibilityLabel={title}
          onError={() => setUseFallback(true)}
        />
      ) : (
        <View className="h-full w-full items-center justify-center gap-1 px-6">
          <Text className="text-4xl font-bold text-neutral-500 dark:text-neutral-400">{initialOf(title)}</Text>
          <Text numberOfLines={1} className="text-sm font-medium text-neutral-500 dark:text-neutral-400">
            {title}
          </Text>
        </View>
      )}
      <Svg style={{ position: "absolute", top: 0, left: 0, right: 0, bottom: 0 }} pointerEvents="none">
        <Defs>
          <LinearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
            <Stop offset="0.45" stopColor={fadeColor} stopOpacity="0" />
            <Stop offset="1" stopColor={fadeColor} stopOpacity="1" />
          </LinearGradient>
        </Defs>
        <Rect x="0" y="0" width="100%" height="100%" fill={`url(#${gradientId})`} />
      </Svg>
    </View>
  );
}

interface EpisodeRowProps {
  episode: MediaSummary;
  onPress: () => void;
}

function EpisodeRow({ episode, onPress }: EpisodeRowProps) {
  const [imageFailed, setImageFailed] = useState(false);
  const progress = Math.min(100, Math.max(0, episode.progressPct));
  const numberLabel =
    episode.seasonNumber !== null && episode.episodeNumber !== null
      ? TEXTS.detail.seasonEpisodeLabel(episode.seasonNumber, episode.episodeNumber)
      : episode.episodeNumber !== null
        ? TEXTS.detail.episodeLabel(episode.episodeNumber)
        : TEXTS.detail.episodeFallbackLabel;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${numberLabel}: ${episode.title}`}
      onPress={onPress}
      className="flex-row items-center gap-3 rounded-xl border border-neutral-200 bg-white p-2 active:opacity-80 dark:border-neutral-800 dark:bg-neutral-900"
    >
      <View className="aspect-video w-28 shrink-0 overflow-hidden rounded-lg bg-neutral-200 dark:bg-neutral-800">
        {!imageFailed ? (
          <Image
            source={{ uri: absoluteMediaUrl(episode.posterUrl) ?? mediaThumbnailUrl(episode.id) }}
            style={{ width: "100%", height: "100%" }}
            contentFit="cover"
            transition={200}
            recyclingKey={String(episode.id)}
            onError={() => setImageFailed(true)}
            accessibilityLabel={episode.title}
          />
        ) : (
          <View className="h-full w-full items-center justify-center">
            <Text className="text-lg font-bold text-neutral-500 dark:text-neutral-400">
              {episode.episodeNumber !== null ? String(episode.episodeNumber) : initialOf(episode.title)}
            </Text>
          </View>
        )}
      </View>
      <View className="flex-1 gap-1">
        <View className="flex-row flex-wrap items-center gap-1.5">
          <Text className="text-xs font-semibold text-neutral-500 dark:text-neutral-400">{numberLabel}</Text>
          {episode.watchStatus !== "none" ? (
            <Text className="text-xs font-medium text-blue-600 dark:text-blue-400">
              {TEXTS.watchStatus[episode.watchStatus]}
            </Text>
          ) : null}
          {!episode.available ? (
            <Text className="text-xs font-medium text-red-600 dark:text-red-400">{TEXTS.common.unavailable}</Text>
          ) : null}
        </View>
        <Text numberOfLines={2} className="text-sm font-semibold text-neutral-900 dark:text-neutral-100">
          {episode.title}
        </Text>
        <View className="flex-row flex-wrap items-center gap-2">
          {episode.durationSecs !== null ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">
              {formatDuration(episode.durationSecs)}
            </Text>
          ) : null}
          {progress > 0 ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">{TEXTS.common.percentSeen(progress)}</Text>
          ) : null}
        </View>
        {progress > 0 ? (
          <View className="h-1 overflow-hidden rounded-full bg-neutral-200 dark:bg-neutral-800">
            <View className="h-1 bg-blue-500" style={{ width: `${progress}%` }} />
          </View>
        ) : null}
      </View>
      <Icon name="chevron-right" size={20} color="#a3a3a3" />
    </Pressable>
  );
}

function groupEpisodesBySeason(episodes: MediaSummary[]): SeasonSummary[] {
  const grouped = new Map<number, MediaSummary[]>();
  for (const episode of episodes) {
    const season = episode.seasonNumber ?? 1;
    const list = grouped.get(season) ?? [];
    list.push(episode);
    grouped.set(season, list);
  }
  return [...grouped.entries()]
    .sort(([a], [b]) => Number(a === 0) - Number(b === 0) || a - b)
    .map(([seasonNumber, seasonEpisodes]) => ({ seasonNumber, title: null, episodes: seasonEpisodes }));
}

function episodeLabel(episode: MediaSummary): string {
  if (episode.seasonNumber !== null && episode.episodeNumber !== null) {
    return TEXTS.detail.seasonEpisodeLabel(episode.seasonNumber, episode.episodeNumber);
  }
  if (episode.episodeNumber !== null) {
    return TEXTS.detail.episodeLabel(episode.episodeNumber);
  }
  return TEXTS.detail.episodeFallbackLabel;
}

interface MediaDetailInnerProps {
  numericId: number | null;
  wantPlay: boolean;
  onBack?: () => void;
  onSelectMedia?: (id: number) => void;
  hidePlayer: boolean;
}

function MediaDetailInner({ numericId, wantPlay, onBack, onSelectMedia, hidePlayer }: MediaDetailInnerProps) {
  const detailQuery = useLibraryDetail(numericId);
  const patchMutation = usePatchWatchState(numericId ?? 0);
  const tabSwipe = useHorizontalTabSwipe();
  const { showNsfw } = useAppPreferences();
  const insets = useSafeAreaInsets();
  const { colorScheme } = useColorScheme();
  const isDark = colorScheme === "dark";

  const [playerStarted, setPlayerStarted] = useState(wantPlay);
  const [pendingAction, setPendingAction] = useState<string | null>(null);
  const [nsfwWarningVisible, setNsfwWarningVisible] = useState(false);
  const [externalError, setExternalError] = useState<string | null>(null);
  const [selectedSeason, setSelectedSeason] = useState<number | null>(null);
  const [contentSearch, setContentSearch] = useState("");
  const [contentTab, setContentTab] = useState<"containers" | "videos">("containers");
  const { width: windowWidth } = useWindowDimensions();

  const seasons = useMemo<SeasonSummary[]>(() => {
    const data = detailQuery.data;
    if (!data) {
      return [];
    }
    return data.seasons.length > 0 ? data.seasons : groupEpisodesBySeason(data.episodes);
  }, [detailQuery.data]);

  const goBack = () => {
    if (onBack) {
      onBack();
      return;
    }
    if (router.canGoBack()) {
      router.back();
      return;
    }
    router.replace("/");
  };

  const openEpisode = (episode: MediaSummary, play = false) => {
    if (onSelectMedia) {
      onSelectMedia(episode.id);
      return;
    }
    router.push({
      pathname: "/media/[id]",
      params: play ? { id: String(episode.id), play: "1" } : { id: String(episode.id) },
    });
  };

  const header = (
    <Button variant="secondary" size="sm" className="self-start" onPress={goBack}>
      <>
        <Icon name="arrow-left" size={16} color="#737373" />
        <Text className="text-sm font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.common.back}</Text>
      </>
    </Button>
  );

  if (numericId === null) {
    return (
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
        <View className="flex-1 gap-4 p-4">
          {header}
          <EmptyState title={TEXTS.detail.invalidLinkTitle} description={TEXTS.detail.invalidLinkDescription} />
        </View>
      </SafeAreaView>
    );
  }

  if (detailQuery.isPending) {
    return (
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
        <View className="flex-1 gap-4 p-4">
          {header}
          <View className="aspect-video w-full rounded-xl bg-neutral-200 dark:bg-neutral-800" />
          <Loading message={TEXTS.detail.loadingDetail} />
        </View>
      </SafeAreaView>
    );
  }

  if (detailQuery.isError || !detailQuery.data) {
    const message =
      detailQuery.error instanceof Error ? detailQuery.error.message : TEXTS.common.backendUnavailable;
    return (
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
        <View className="flex-1 gap-4 p-4">
          {header}
          <EmptyState
            title={TEXTS.detail.loadErrorTitle}
            description={message}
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
        </View>
      </SafeAreaView>
    );
  }

  const detail = detailQuery.data;
  const status = detail.watchState.status;
  const favorite = detail.watchState.favorite;
  const progress = Math.min(100, Math.max(0, detail.progressPct));
  const knownDuration = detail.durationSecs ?? detail.watchState.durationSecs;
  const canResume =
    !detail.isContainer &&
    status !== "watched" &&
    detail.watchState.positionSecs > 0 &&
    knownDuration !== null &&
    detail.watchState.positionSecs < knownDuration * 0.95;
  const verLabel = status === "watched" ? TEXTS.detail.watchAgain : canResume ? TEXTS.detail.continueWatching : TEXTS.detail.watch;

  const watchingSeason =
    seasons.find((season) => season.episodes.some((episode) => episode.watchStatus === "watching"))?.seasonNumber ??
    seasons.find((season) => season.seasonNumber !== 0)?.seasonNumber ??
    seasons[0]?.seasonNumber ??
    null;
  const activeSeason =
    selectedSeason !== null && seasons.some((season) => season.seasonNumber === selectedSeason)
      ? selectedSeason
      : watchingSeason;
  const activeSeasonData = seasons.find((season) => season.seasonNumber === activeSeason) ?? null;
  const activeEpisodes = activeSeasonData?.episodes ?? detail.episodes;
  const allChildContainers = activeEpisodes.filter((episode) => episode.isContainer);
  const allChildVideos = activeEpisodes.filter((episode) => !episode.isContainer);
  const normalizedContentSearch = contentSearch.trim().toLowerCase();
  const filteredEpisodes = activeEpisodes.filter(
    (episode) =>
      normalizedContentSearch.length === 0 || episode.title.toLowerCase().includes(normalizedContentSearch),
  );
  const childContainers = filteredEpisodes.filter((episode) => episode.isContainer);
  const childVideos = filteredEpisodes.filter((episode) => !episode.isContainer);
  const showContentTabs = allChildContainers.length > 0 && allChildVideos.length > 0;
  const activeContentTab =
    contentTab === "videos" && allChildVideos.length > 0 && showContentTabs
      ? "videos"
      : allChildContainers.length > 0
        ? "containers"
        : "videos";
  const activeGroupEmpty =
    activeContentTab === "containers" ? childContainers.length === 0 : childVideos.length === 0;
  const containerCardWidth = Math.max(0, Math.floor((windowWidth - 32 - 12) / 2));
  const containerRows: MediaSummary[][] = [];
  for (let index = 0; index < childContainers.length; index += 2) {
    containerRows.push(childContainers.slice(index, index + 2));
  }

  const resumeEpisode = detail.episodes.find((episode) => episode.watchStatus === "watching" && episode.available);
  const firstAvailableEpisode = detail.episodes.find((episode) => episode.available) ?? null;
  const seriesPlayTarget = resumeEpisode ?? firstAvailableEpisode;
  const isFolderContainer =
    detail.isContainer;
  const seriesPlayLabel = isFolderContainer
    ? resumeEpisode
      ? TEXTS.detail.continueWatching
      : TEXTS.detail.watch
    : resumeEpisode
      ? TEXTS.detail.continueEpisode(episodeLabel(resumeEpisode))
      : TEXTS.detail.playFirstEpisode;

  const handlePatch = (action: string, body: WatchStatePatch) => {
    setPendingAction(action);
    patchMutation.mutate(body, {
      onSettled: () => setPendingAction(null),
    });
  };

  const handleOpenRating = () => {
    const url = detail.ratingUrl;
    if (!url) {
      return;
    }
    if (detail.nsfw && !nsfwWarningVisible) {
      setNsfwWarningVisible(true);
      return;
    }
    setExternalError(null);
    void openBrowserAsync(url).catch(() => {
      setExternalError(TEXTS.detail.externalOpenError);
    });
  };

  const bannerUri = absoluteMediaUrl(detail.backdropUrl) ?? mediaBannerUrl(detail.id);
  const fallbackUri = absoluteMediaUrl(detail.posterUrl) ?? mediaThumbnailUrl(detail.id);
  const parentId = detail.parentId;
  const bannerPlayButton =
    detail.isContainer && seriesPlayTarget && !(hidePlayer && detail.parentId === null) ? (
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={seriesPlayLabel}
        onPress={() => openEpisode(seriesPlayTarget, true)}
        className="size-18 items-center justify-center rounded-full bg-blue-600 shadow-lg shadow-black/30 active:opacity-80"
        style={{ paddingLeft: 2 }}
      >
        <Icon name="play" size={64} color="#ffffff" />
      </Pressable>
    ) : !detail.isContainer &&
      detail.available &&
      !playerStarted &&
      !(hidePlayer && detail.parentId !== null) ? (
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={verLabel}
        onPress={() => setPlayerStarted(true)}
        className="size-18 items-center justify-center rounded-full bg-blue-600 shadow-lg shadow-black/30 active:opacity-80"
        style={{ paddingLeft: 2 }}
      >
        <Icon name="play" size={64} color="#ffffff" />
      </Pressable>
    ) : null;

  return (
    <AnimatedScreen>
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["bottom"]} {...tabSwipe}>
        <ScrollView
          className="flex-1"
          contentContainerStyle={{ padding: 16, paddingBottom: 32, gap: 16 }}
          showsVerticalScrollIndicator={false}
        >
          <View style={{ marginHorizontal: -16, marginTop: -16, position: "relative" }}>
            <DetailBanner
              key={`${detail.id}-${bannerUri ?? ""}-${fallbackUri ?? ""}`}
              bannerUri={bannerUri}
              fallbackUri={fallbackUri}
              title={detail.title}
              fadeColor={isDark ? "#0a0a0a" : "#fafafa"}
            />
            <View
              className="flex-col items-center gap-2"
              style={{ position: "absolute", right: 16, top: insets.top + 8 }}
            >
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={status === "watched" ? TEXTS.detail.unmarkSeen : TEXTS.detail.markSeen}
                accessibilityState={{ disabled: patchMutation.isPending, selected: status === "watched" }}
                disabled={patchMutation.isPending}
                onPress={() => handlePatch("watch-status", { status: status === "watched" ? "none" : "watched" })}
                className={`h-10 w-10 items-center justify-center rounded-full border active:opacity-80 ${
                  status === "watched"
                    ? "border-blue-600 bg-blue-600/10"
                    : "border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900"
                }`}
                style={{ opacity: patchMutation.isPending ? 0.5 : 1 }}
              >
                {pendingAction === "watch-status" ? (
                  <ActivityIndicator size="small" color="#2563eb" />
                ) : (
                  <Icon name="check" size={20} color={status === "watched" ? "#2563eb" : "#737373"} />
                )}
              </Pressable>
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={favorite ? TEXTS.detail.favoriteRemove : TEXTS.detail.favoriteAdd}
                accessibilityState={{ disabled: patchMutation.isPending, selected: favorite }}
                disabled={patchMutation.isPending}
                onPress={() => handlePatch("favorite", { favorite: !favorite })}
                className={`h-10 w-10 items-center justify-center rounded-full border active:opacity-80 ${
                  favorite
                    ? "border-red-600 bg-red-600/10"
                    : "border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900"
                }`}
                style={{ opacity: patchMutation.isPending ? 0.5 : 1 }}
              >
                {pendingAction === "favorite" ? (
                  <ActivityIndicator size="small" color="#dc2626" />
                ) : (
                  <Icon
                    name={favorite ? "heart" : "heart-outline"}
                    size={20}
                    color={favorite ? "#dc2626" : "#737373"}
                  />
                )}
              </Pressable>
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={status === "dropped" ? TEXTS.detail.droppedRemove : TEXTS.detail.droppedAdd}
                accessibilityState={{ disabled: patchMutation.isPending, selected: status === "dropped" }}
                disabled={patchMutation.isPending}
                onPress={() =>
                  handlePatch("dropped", { status: status === "dropped" ? "none" : "dropped" })
                }
                className={`h-10 w-10 items-center justify-center rounded-full border active:opacity-80 ${
                  status === "dropped"
                    ? "border-amber-600 bg-amber-600/10"
                    : "border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900"
                }`}
                style={{ opacity: patchMutation.isPending ? 0.5 : 1 }}
              >
                {pendingAction === "dropped" ? (
                  <ActivityIndicator size="small" color="#d97706" />
                ) : (
                  <Icon
                    name={status === "dropped" ? "eye" : "eye-outline"}
                    size={20}
                    color={status === "dropped" ? "#d97706" : "#737373"}
                  />
                )}
              </Pressable>
            </View>
            {bannerPlayButton ? (
              <View style={{ position: "absolute", right: 16, bottom: 16 }}>{bannerPlayButton}</View>
            ) : null}
          </View>

          <View className="-mt-2 gap-2">
            <View className="flex-row items-start gap-3">
              <View className="flex-1 gap-1">
                {parentId !== null && detail.parentTitle ? (
                  <Pressable
                    accessibilityRole="link"
                    accessibilityLabel={detail.parentTitle}
                    onPress={() => {
                      if (onSelectMedia) {
                        onSelectMedia(parentId);
                        return;
                      }
                      router.push({ pathname: "/media/[id]", params: { id: String(parentId) } });
                    }}
                  >
                    <Text className="text-sm font-semibold text-blue-600 dark:text-blue-400">{detail.parentTitle}</Text>
                  </Pressable>
                ) : null}
                <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{detail.title}</Text>
              </View>
            </View>
            {patchMutation.isError ? (
              <Text className="text-xs text-red-600 dark:text-red-400">{TEXTS.detail.saveError}</Text>
            ) : null}
            <View className="flex-row flex-wrap gap-1.5">
              {detail.year !== null ? <Badge label={formatYear(detail.year)} /> : null}
              {!detail.isContainer && detail.durationSecs !== null ? (
                <Badge label={formatDuration(detail.durationSecs)} />
              ) : null}
              {detail.isContainer ? (
                <Badge
                  label={
                    detail.episodes.every((episode) => episode.episodeNumber === null)
                      ? `${detail.episodeCount ?? detail.episodes.length} videos`
                      : TEXTS.detail.episodesCount(detail.episodeCount ?? detail.episodes.length)
                  }
                />
              ) : null}
              {detail.isContainer && detail.seasonCount !== null && detail.seasonCount > 1 ? (
                <Badge label={`${detail.seasonCount} ${detail.seasonCount === 1 ? "temporada" : "temporadas"}`} />
              ) : null}
              {detail.nsfw ? <Badge label={TEXTS.common.nsfw} /> : null}
              {!detail.available ? <Badge label={TEXTS.common.unavailable} /> : null}
            </View>
            {progress > 0 ? (
              <View className="gap-1">
                <View className="h-1.5 overflow-hidden rounded-full bg-neutral-200 dark:bg-neutral-800">
                  <View className="h-1.5 bg-blue-500" style={{ width: `${progress}%` }} />
                </View>
                <Text className="text-xs text-neutral-500 dark:text-neutral-400">{TEXTS.common.percentSeen(progress)}</Text>
              </View>
            ) : null}
            {detail.tags.length > 0 ? (
              <View className="gap-2">
                <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
                  {TEXTS.common.tagsLabel}
                </Text>
                <View className="flex-row flex-wrap gap-1.5">
                  {detail.tags.map((tag) => (
                    <View
                      key={tag}
                      className="rounded-full border border-neutral-300 px-3 py-1.5 dark:border-neutral-700"
                    >
                      <Text className="text-sm font-medium text-neutral-700 dark:text-neutral-300">{tag}</Text>
                    </View>
                  ))}
                </View>
              </View>
            ) : null}
          </View>

          {hidePlayer && detail.parentId === null && detail.isContainer ? null : detail.isContainer ? (
            seriesPlayTarget ? null : (
              <Card className="gap-1">
                <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.common.unavailable}</Text>
                <Text className="text-sm text-neutral-600 dark:text-neutral-400">{TEXTS.detail.unavailableDescription}</Text>
              </Card>
            )
          ) : detail.available ? (
            playerStarted || (hidePlayer && detail.parentId !== null) ? (
              <MediaPlayer
                key={detail.id}
                id={detail.id}
                watchState={detail.watchState}
                knownDurationSecs={detail.durationSecs}
                title={detail.title}
                autoPlay
              />
            ) : (
              <View className="gap-1.5">
                {canResume && knownDuration !== null ? (
                  <Text className="text-center text-xs text-neutral-500 dark:text-neutral-400">
                    {TEXTS.detail.resumeAt(formatDuration(detail.watchState.positionSecs), formatDuration(knownDuration))}
                  </Text>
                ) : null}
              </View>
            )
          ) : (
            <Card className="gap-1">
              <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.common.unavailable}</Text>
              <Text className="text-sm text-neutral-600 dark:text-neutral-400">{TEXTS.detail.unavailableDescription}</Text>
            </Card>
          )}

          <View className="gap-1">
            <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
              {TEXTS.detail.synopsisLabel}
            </Text>
            <Text className="text-sm leading-5 text-neutral-700 dark:text-neutral-200">
              {detail.description ?? TEXTS.detail.noDescription}
            </Text>
          </View>

          {detail.ratingUrl ? (
            <View className="gap-2">
              {nsfwWarningVisible ? (
                <Card>
                  <Text className="text-sm text-neutral-700 dark:text-neutral-200">{TEXTS.detail.nsfwExternalWarning}</Text>
                </Card>
              ) : null}
              <View className="flex-row flex-wrap gap-2">
                <Button variant="secondary" size="sm" onPress={handleOpenRating}>
                  {nsfwWarningVisible ? TEXTS.detail.openExternal : TEXTS.detail.viewExternalRating}
                </Button>
                {nsfwWarningVisible ? (
                  <Button variant="ghost" size="sm" onPress={() => setNsfwWarningVisible(false)}>
                    {TEXTS.common.cancel}
                  </Button>
                ) : null}
              </View>
              {externalError ? (
                <Text className="text-xs text-red-600 dark:text-red-400">{externalError}</Text>
              ) : null}
            </View>
          ) : null}

          {detail.isContainer ? (
            <View className="gap-3">
              <View className="flex-row flex-wrap items-baseline gap-2">
                <Text className="text-lg font-bold text-neutral-900 dark:text-neutral-50">
                  {isFolderContainer ? TEXTS.detail.folderContentsTitle : TEXTS.detail.episodesTitle}
                </Text>
                {activeSeasonData && !isFolderContainer ? (
                  <Text className="text-sm text-neutral-500 dark:text-neutral-400">
                    {activeSeasonData.title ?? TEXTS.detail.seasonLabel(activeSeasonData.seasonNumber)}
                  </Text>
                ) : null}
              </View>
              {seasons.length === 0 || detail.episodes.length === 0 ? (
                <EmptyState title={TEXTS.detail.noEpisodesTitle} description={TEXTS.detail.noEpisodesDescription} />
              ) : (
                <>
                  {seasons.length > 1 ? (
                    <View className="flex-row flex-wrap gap-2">
                      {seasons.map((season) => (
                        <Chip
                          key={season.seasonNumber}
                          label={season.title ?? TEXTS.detail.seasonLabel(season.seasonNumber)}
                          selected={season.seasonNumber === activeSeason}
                          onPress={() => setSelectedSeason(season.seasonNumber)}
                        />
                      ))}
                    </View>
                  ) : null}
                  <Input
                    placeholder={TEXTS.library.searchPlaceholder}
                    value={contentSearch}
                    onChangeText={setContentSearch}
                    autoCapitalize="none"
                    returnKeyType="search"
                  />
                  {showContentTabs ? (
                    <View className="flex-row gap-2">
                      <Chip
                        label={TEXTS.detail.containersTitle}
                        selected={activeContentTab === "containers"}
                        onPress={() => setContentTab("containers")}
                      />
                      <Chip
                        label={TEXTS.detail.videosTitle}
                        selected={activeContentTab === "videos"}
                        onPress={() => setContentTab("videos")}
                      />
                    </View>
                  ) : null}
                  {activeGroupEmpty ? (
                    <EmptyState
                      title={TEXTS.library.emptyFilteredTitle}
                      description={TEXTS.library.emptyFilteredDescription}
                    />
                  ) : activeContentTab === "containers" ? (
                    <View className="gap-3">
                      {containerRows.map((row) => (
                        <View key={row[0].id} className="flex-row gap-3">
                          {row.map((item) => (
                            <PosterCard
                              key={item.id}
                              item={item}
                              width={containerCardWidth}
                              revealNsfw={showNsfw}
                              onPress={() => openEpisode(item, false)}
                            />
                          ))}
                        </View>
                      ))}
                    </View>
                  ) : (
                    <View className="gap-3">
                      {childVideos.map((episode) => (
                        <EpisodeRow key={episode.id} episode={episode} onPress={() => openEpisode(episode, true)} />
                      ))}
                    </View>
                  )}
                </>
              )}
            </View>
          ) : null}
        </ScrollView>
        <View
          pointerEvents="box-none"
          style={{ position: "absolute", left: 16, right: 16, top: insets.top + 8 }}
        >
          {header}
        </View>
      </SafeAreaView>
    </AnimatedScreen>
  );
}

interface MediaDetailScreenProps {
  embeddedId?: number | null;
  onBack?: () => void;
  onSelectMedia?: (id: number) => void;
  hidePlayer?: boolean;
}

export default function MediaDetailScreen({
  embeddedId,
  onBack,
  onSelectMedia,
  hidePlayer = false,
}: MediaDetailScreenProps = {}) {
  const params = useLocalSearchParams<{ id: string | string[]; play?: string | string[] }>();
  const numericId = embeddedId !== undefined ? embeddedId : parseMediaId(params.id);
  const playParam = Array.isArray(params.play) ? params.play[0] : params.play;
  const wantPlay = embeddedId !== undefined ? false : playParam === "1";

  return (
    <MediaDetailInner
      key={`${numericId ?? "invalid"}-${wantPlay ? "play" : "idle"}`}
      numericId={numericId}
      wantPlay={wantPlay}
      onBack={onBack}
      onSelectMedia={onSelectMedia}
      hidePlayer={hidePlayer}
    />
  );
}
