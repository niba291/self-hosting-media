import { useRouter } from "expo-router";
import { useCallback, useState } from "react";
import { useSearchQuery } from "@/hooks/use-search-query";
import { useTags } from "@/hooks/use-tags";
import type { MediaSummary, UseMediaBrowseOptions, UseMediaBrowseResult } from "@/interfaces";
import { mediaHref } from "@/utils/media";

export function useMediaBrowse({
  source,
  order,
  tagsParams,
}: UseMediaBrowseOptions = {}): UseMediaBrowseResult {
  const router = useRouter();
  const [tag, setTag] = useState<string | undefined>(undefined);
  const { searchText, setSearchText, query: debouncedQuery, clear: clearSearch } = useSearchQuery();
  const tagsQuery = useTags(tagsParams);

  const hasQuery = debouncedQuery.length > 0;
  const hasActiveFilters = tag !== undefined || hasQuery;

  const clearFilters = useCallback(() => {
    setTag(undefined);
    clearSearch();
  }, [clearSearch]);

  const openMedia = useCallback(
    (item: MediaSummary) => {
      router.push(
        mediaHref(
          item,
          source
            ? { source, tag, q: hasQuery ? debouncedQuery : undefined, order }
            : undefined,
        ),
      );
    },
    [router, source, tag, order, hasQuery, debouncedQuery],
  );

  return {
    tag,
    setTag,
    searchText,
    setSearchText,
    debouncedQuery,
    hasQuery,
    hasActiveFilters,
    tagsQuery,
    clearFilters,
    openMedia,
  };
}
