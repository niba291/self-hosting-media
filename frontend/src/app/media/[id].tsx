import { router, useLocalSearchParams } from "expo-router";
import { openBrowserAsync } from "expo-web-browser";
import { useColorScheme } from "nativewind";
import { useMemo, useState } from "react";
import { ActivityIndicator, Pressable, ScrollView, Text, useWindowDimensions, View } from "react-native";
import { SafeAreaView, useSafeAreaInsets } from "react-native-safe-area-context";
import { DetailBanner } from "@/components/media/detail-banner";
import { EpisodeRow } from "@/components/media/episode-row";
import { PosterCard } from "@/components/media/poster-card";
import { MediaPlayer } from "@/components/player/media-player";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Chip } from "@/components/ui/chip";
import { EmptyState } from "@/components/ui/empty-state";
import { Icon } from "@/components/ui/icon";
import { Input } from "@/components/ui/input";
import { Loading } from "@/components/ui/loading";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { useLibraryDetail } from "@/hooks/use-media";
import { usePatchWatchState } from "@/hooks/use-watch-state";
import type { MediaSummary, SeasonSummary, WatchStatePatch } from "@/utils/api";
import { formatDuration, formatYear } from "@/utils/format";
import { bannerUri, episodeLabel, groupEpisodesBySeason, posterUri } from "@/utils/media";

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

function Badge({ label }: { label: string }) {
  return (
    <View className="rounded-md bg-neutral-200 px-2 py-0.5 dark:bg-neutral-800">
      <Text className="text-xs font-semibold text-neutral-700 dark:text-neutral-200">{label}</Text>
    </View>
  );
}

interface MediaDetailContentProps {
  numericId: number | null;
}

function MediaDetailContent({ numericId }: MediaDetailContentProps) {
  const detailQuery = useLibraryDetail(numericId);
  const patchMutation = usePatchWatchState(numericId ?? 0);
  const { showNsfw } = useAppPreferences();
  const insets = useSafeAreaInsets();
  const { colorScheme } = useColorScheme();
  const isDark = colorScheme === "dark";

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
    if (router.canGoBack()) {
      router.back();
      return;
    }
    router.replace("/");
  };

  const openEpisode = (episode: MediaSummary) => {
    router.push({ pathname: "/media/[id]", params: { id: String(episode.id) } });
  };

  const header = (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={TEXTS.common.back}
      onPress={goBack}
      className="h-10 w-10 items-center justify-center rounded-full border border-white/40 bg-white/60 backdrop-blur-sm active:opacity-80 dark:border-white/20 dark:bg-neutral-900/60"
    >
      <Icon name="arrow-left" size={20} color={isDark ? "#a3a3a3" : "#737373"} />
    </Pressable>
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
  const seriesPlayLabel = detail.isContainer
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

  const banner = bannerUri(detail);
  const poster = posterUri(detail);
  const parentId = detail.parentId;
  const bannerPlayButton =
    detail.isContainer && seriesPlayTarget ? (
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={seriesPlayLabel}
        onPress={() => openEpisode(seriesPlayTarget)}
        className="size-18 items-center justify-center rounded-full bg-blue-600/85 backdrop-blur-sm shadow-lg shadow-black/30 active:opacity-80"
        style={{ paddingLeft: 2 }}
      >
        <Icon name="play" size={64} color="#ffffff" />
      </Pressable>
    ) : null;

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["bottom"]}>
      <ScrollView
        className="flex-1"
        contentContainerStyle={{ padding: 16, paddingBottom: 32, gap: 16 }}
        showsVerticalScrollIndicator={false}
      >
        <View style={{ marginHorizontal: -16, marginTop: -16, position: "relative" }}>
          <DetailBanner
            key={`${detail.id}-${banner ?? ""}-${poster ?? ""}`}
            bannerUri={banner}
            fallbackUri={poster}
            title={detail.title}
            fadeColor={isDark ? "#0a0a0a" : "#fafafa"}
          />
          {!detail.isContainer && detail.available ? (
            <MediaPlayer
              key={detail.id}
              id={detail.id}
              watchState={detail.watchState}
              knownDurationSecs={detail.durationSecs}
              title={detail.title}
              autoPlay
              fill
              nativeControls={false}
            />
          ) : null}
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
                  ? "border-blue-600 bg-blue-600/10 backdrop-blur-sm"
                  : "border-white/40 bg-white/60 backdrop-blur-sm dark:border-white/20 dark:bg-neutral-900/60"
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
                  ? "border-red-600 bg-red-600/10 backdrop-blur-sm"
                  : "border-white/40 bg-white/60 backdrop-blur-sm dark:border-white/20 dark:bg-neutral-900/60"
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
              onPress={() => handlePatch("dropped", { status: status === "dropped" ? "none" : "dropped" })}
              className={`h-10 w-10 items-center justify-center rounded-full border active:opacity-80 ${
                status === "dropped"
                  ? "border-amber-600 bg-amber-600/10 backdrop-blur-sm"
                  : "border-white/40 bg-white/60 backdrop-blur-sm dark:border-white/20 dark:bg-neutral-900/60"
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
                  onPress={() => router.push({ pathname: "/media/[id]", params: { id: String(parentId) } })}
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
        </View>

        {detail.isContainer ? (
          seriesPlayTarget ? null : (
            <Card className="gap-1">
              <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.common.unavailable}</Text>
              <Text className="text-sm text-neutral-600 dark:text-neutral-400">{TEXTS.detail.unavailableDescription}</Text>
            </Card>
          )
        ) : detail.available ? (
          canResume && knownDuration !== null ? (
            <Text className="text-center text-xs text-neutral-500 dark:text-neutral-400">
              {TEXTS.detail.resumeAt(formatDuration(detail.watchState.positionSecs), formatDuration(knownDuration))}
            </Text>
          ) : null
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
            {externalError ? <Text className="text-xs text-red-600 dark:text-red-400">{externalError}</Text> : null}
          </View>
        ) : null}

        {detail.isContainer ? (
          <View className="gap-3">
            <Text className="text-lg font-bold text-neutral-900 dark:text-neutral-50">
              {TEXTS.detail.folderContentsTitle}
            </Text>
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
                            onPress={() => openEpisode(item)}
                          />
                        ))}
                      </View>
                    ))}
                  </View>
                ) : (
                  <View className="gap-3">
                    {childVideos.map((episode) => (
                      <EpisodeRow key={episode.id} episode={episode} onPress={() => openEpisode(episode)} />
                    ))}
                  </View>
                )}
              </>
            )}
          </View>
        ) : null}
      </ScrollView>
      <View pointerEvents="box-none" style={{ position: "absolute", left: 16, right: 16, top: insets.top + 8 }}>
        {header}
      </View>
    </SafeAreaView>
  );
}

export default function MediaDetailScreen() {
  const params = useLocalSearchParams<{ id: string | string[] }>();
  const numericId = parseMediaId(params.id);

  return <MediaDetailContent key={numericId ?? "invalid"} numericId={numericId} />;
}
