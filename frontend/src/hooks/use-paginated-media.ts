import { keepPreviousData, useInfiniteQuery, type QueryKey } from "@tanstack/react-query";
import { useMemo } from "react";
import type { PaginatedMedia } from "@/utils/api";

interface PaginatedMediaQueryOptions {
  queryKey: QueryKey;
  fetchPage: (page: number) => Promise<PaginatedMedia>;
  enabled?: boolean;
}

export function usePaginatedMediaQuery({
  queryKey,
  fetchPage,
  enabled = true,
}: PaginatedMediaQueryOptions) {
  const query = useInfiniteQuery({
    queryKey,
    queryFn: ({ pageParam }) => fetchPage(pageParam),
    enabled,
    initialPageParam: 1,
    getNextPageParam: (lastPage) => (lastPage.hasMore ? lastPage.page + 1 : undefined),
    placeholderData: keepPreviousData,
  });

  const items = useMemo(() => query.data?.pages.flatMap((page) => page.items) ?? [], [query.data]);
  const total = query.data?.pages[0]?.total ?? 0;

  return { ...query, items, total };
}
