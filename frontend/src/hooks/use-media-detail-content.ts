import type { Href } from "expo-router";
import { router } from "expo-router";
import { openBrowserAsync } from "expo-web-browser";
import { useCallback, useMemo, useState } from "react";
import { useContentWidth } from "@/hooks/use-content-width";
import { TEXTS } from "@/config/texts";
import type { DetailContentTab, MediaSummary, WatchStatePatch } from "@/interfaces";
import { useLibraryDetail } from "@/hooks/use-media";
import { useSortOrder } from "@/hooks/use-sort-order";
import { usePatchWatchState } from "@/hooks/use-watch-state";
import { containerHref as mediaContainerHref, mediaHref } from "@/utils/media";
import { goBackOr } from "@/utils/navigation";
import {
  chunkItems,
  collectEpisodeTags,
  filterEpisodesByTag,
  filterEpisodesByTitle,
  resolveActiveEpisodes,
  resolveActiveSeasonNumber,
  resolveContentTab,
  resolveDetailSeasons,
  resolvePlayTarget,
  sortEpisodes,
  splitEpisodes,
  visibleCollectionTags,
} from "@/utils/media-detail";

export function useMediaDetailContent(
  numericId: number | null,
  containerHref: (id: number) => Href = mediaContainerHref,
) {
  const detailQuery = useLibraryDetail(numericId);
  const patchMutation = usePatchWatchState(numericId ?? 0);
  const windowWidth = useContentWidth();

  const [pendingAction, setPendingAction] = useState<string | null>(null);
  const [externalError, setExternalError] = useState<string | null>(null);
  const [selectedSeason, setSelectedSeason] = useState<number | null>(null);
  const [selectedTag, setSelectedTag] = useState<string | undefined>(undefined);
  const [contentSearch, setContentSearch] = useState("");
  const [contentTab, setContentTab] = useState<DetailContentTab>("containers");
  const { order: detailOrder, toggleOrder: toggleDetailOrder } = useSortOrder("asc");

  const detail = detailQuery.data ?? null;
  const seasons = useMemo(() => (detail ? resolveDetailSeasons(detail) : []), [detail]);
  const activeSeason = useMemo(
    () => resolveActiveSeasonNumber(seasons, selectedSeason),
    [seasons, selectedSeason],
  );
  const activeEpisodes = useMemo(
    () => (detail ? resolveActiveEpisodes(detail, seasons, activeSeason) : []),
    [detail, seasons, activeSeason],
  );
  const allGroups = useMemo(() => splitEpisodes(activeEpisodes), [activeEpisodes]);
  const availableTags = useMemo(() => collectEpisodeTags(activeEpisodes), [activeEpisodes]);
  const tags = useMemo(
    () => (detail ? visibleCollectionTags(availableTags, detail.title) : []),
    [availableTags, detail],
  );
  const taggedEpisodes = useMemo(
    () => filterEpisodesByTag(activeEpisodes, selectedTag),
    [activeEpisodes, selectedTag],
  );
  const filteredEpisodes = useMemo(
    () => filterEpisodesByTitle(taggedEpisodes, contentSearch),
    [taggedEpisodes, contentSearch],
  );
  const sortedEpisodes = useMemo(
    () => sortEpisodes(filteredEpisodes, detailOrder),
    [filteredEpisodes, detailOrder],
  );
  const groups = useMemo(() => splitEpisodes(sortedEpisodes), [sortedEpisodes]);
  const showContentTabs = allGroups.containers.length > 0 && allGroups.videos.length > 0;
  const activeContentTab = resolveContentTab(
    allGroups.containers.length,
    allGroups.videos.length,
    contentTab,
  );
  const activeGroupEmpty =
    activeContentTab === "containers" ? groups.containers.length === 0 : groups.videos.length === 0;
  const containerRows = useMemo(() => chunkItems(groups.containers, 2), [groups.containers]);
  const containerCardWidth = Math.max(0, Math.floor((windowWidth - 32 - 12) / 2));
  const { target: seriesPlayTarget, label: seriesPlayLabel } = useMemo(
    () => resolvePlayTarget(detail?.episodes ?? []),
    [detail?.episodes],
  );

  const handleSelectSeason = useCallback((seasonNumber: number) => {
    setSelectedSeason(seasonNumber);
    setSelectedTag(undefined);
  }, []);

  const goBack = useCallback(() => goBackOr("/"), []);

  const openItem = useCallback(
    (item: MediaSummary) => {
      router.push(item.isContainer ? containerHref(item.id) : mediaHref(item));
    },
    [containerHref],
  );

  const openContainer = useCallback(
    (id: number) => {
      router.push(containerHref(id));
    },
    [containerHref],
  );

  const handlePatch = useCallback(
    (action: string, body: WatchStatePatch) => {
      setPendingAction(action);
      patchMutation.mutate(body, {
        onSettled: () => setPendingAction(null),
      });
    },
    [patchMutation],
  );

  const handleOpenRating = useCallback(() => {
    const url = detail?.ratingUrl;
    if (!url) {
      return;
    }
    setExternalError(null);
    void openBrowserAsync(url).catch(() => {
      setExternalError(TEXTS.detail.externalOpenError);
    });
  }, [detail?.ratingUrl]);

  return {
    detailQuery,
    patchMutation,
    seasons,
    activeSeason,
    setSelectedSeason: handleSelectSeason,
    selectedTag,
    setSelectedTag,
    tags,
    contentSearch,
    setContentSearch,
    detailOrder,
    toggleDetailOrder,
    contentTab,
    setContentTab,
    showContentTabs,
    activeContentTab,
    activeGroupEmpty,
    containerRows,
    containerCardWidth,
    childVideos: groups.videos,
    seriesPlayTarget,
    seriesPlayLabel,
    pendingAction,
    externalError,
    goBack,
    openItem,
    openContainer,
    handlePatch,
    handleOpenRating,
  };
}
