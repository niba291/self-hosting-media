import { useMemo } from "react";
import type { MediaSummary } from "@/api";
import { useContinueWatching, useLibraryDetail, useMediaList } from "@/hooks/use-media";

export interface PlayerSequenceParams {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
}

export function usePlayerSequence({ numericId, source, tag, q }: PlayerSequenceParams) {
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
  }, [detail, parentQuery.data, sourceItems, isSourceActive, isSourceLoading]);

  const initialIndex = useMemo(() => {
    if (sequence.length === 0) {
      return 0;
    }
    const index = sequence.findIndex((item) => item.id === numericId);
    return index >= 0 ? index : 0;
  }, [sequence, numericId]);

  return { detailQuery, detail, parentQuery, sequence, initialIndex };
}
