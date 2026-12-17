import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";
import { useAppPreferences } from "@/context/app-preferences";
import { listTags } from "@/utils/api";

export function useTags() {
  const { excludedContainerIds, serverUrl } = useAppPreferences();
  const query = useQuery({
    queryKey: ["tags", serverUrl, excludedContainerIds],
    queryFn: () => listTags({ excludeContainerIds: excludedContainerIds }),
  });

  const items = useMemo(() => query.data?.items ?? [], [query.data]);

  return { ...query, items };
}
