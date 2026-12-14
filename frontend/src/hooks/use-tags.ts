import { useQuery } from "@tanstack/react-query";
import { useMemo } from "react";
import { listTags } from "@/utils/api";

export function useTags() {
  const query = useQuery({
    queryKey: ["tags"],
    queryFn: () => listTags(),
  });

  const items = useMemo(() => query.data?.items ?? [], [query.data]);

  return { ...query, items };
}
