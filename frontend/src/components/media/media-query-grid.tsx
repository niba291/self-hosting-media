import { SafeAreaView } from "react-native-safe-area-context";
import { MediaGrid } from "@/components/media/media-grid";
import { MediaGridEmpty } from "@/components/media/media-grid-empty";
import type { MediaQueryGridProps } from "@/interfaces";

export function MediaQueryGrid({
  query,
  layout,
  renderItem,
  header,
  errorTitle,
  emptyTitle,
  emptyDescription,
  emptyClassName,
  gridKey,
  hasActiveFilters,
  onClearFilters,
  onRefresh,
  edges = ["top"],
}: MediaQueryGridProps) {
  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={edges}>
      <MediaGrid
        key={gridKey}
        items={query.items}
        layout={layout}
        renderItem={renderItem}
        header={header}
        empty={
          <MediaGridEmpty
            className={emptyClassName}
            isLoading={query.isLoading}
            isError={query.isError}
            error={query.error}
            hasActiveFilters={hasActiveFilters}
            onRetry={() => {
              void query.refetch();
            }}
            onClearFilters={onClearFilters}
            layout={layout}
            errorTitle={errorTitle}
            emptyTitle={emptyTitle}
            emptyDescription={emptyDescription}
          />
        }
        hasNextPage={query.hasNextPage}
        isFetchingNextPage={query.isFetchingNextPage}
        fetchNextPage={query.fetchNextPage}
        onRefresh={onRefresh}
      />
    </SafeAreaView>
  );
}
