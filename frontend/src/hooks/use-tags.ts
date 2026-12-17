import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";
import { useAppPreferences } from "@/context/app-preferences";
import { listTags } from "@/utils/api";

export function useTags() {
  const { excludedContainerIds } = useAppPreferences();
  const query = useQuery({
    queryKey: ["tags", excludedContainerIds],
    queryFn: () => listTags({ excludeContainerIds: excludedContainerIds }),
  });

  const items = useMemo(() => query.data?.items ?? [], [query.data]);

  return { ...query, items };
}
