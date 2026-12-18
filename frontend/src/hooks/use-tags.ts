import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";
import { useAppPreferences } from "@/context/app-preferences";
import { listTags } from "@/utils/api";

export interface UseTagsParams {
  favorite?: boolean;
  includeContainers?: boolean;
  onlyContainers?: boolean;
}

export function useTags(params: UseTagsParams = {}) {
  const { excludedContainerIds, serverUrl } = useAppPreferences();
  const favorite = params.favorite;
  const includeContainers = params.includeContainers;
  const onlyContainers = params.onlyContainers;
  const query = useQuery({
    queryKey: [
      "tags",
      serverUrl,
      excludedContainerIds,
      favorite ?? null,
      includeContainers ?? null,
      onlyContainers ?? null,
    ],
    queryFn: () =>
      listTags({
        favorite,
        includeContainers,
        onlyContainers,
        excludeContainerIds: excludedContainerIds,
      }),
  });

  const items = useMemo(() => query.data?.items ?? [], [query.data]);

  return { ...query, items };
}
