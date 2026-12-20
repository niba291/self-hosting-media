import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { PosterGridSkeleton } from "@/components/media/poster-grid-skeleton";
import { TEXTS } from "@/config/texts";
import type { MediaGridEmptyProps } from "@/interfaces";
import { errorMessage } from "@/utils/errors";

export function MediaGridEmpty({
  isLoading,
  isError,
  error,
  hasActiveFilters,
  onRetry,
  onClearFilters,
  layout,
  errorTitle = TEXTS.library.loadErrorTitle,
  emptyTitle,
  emptyDescription,
  className,
}: MediaGridEmptyProps) {
  if (isLoading) {
    return <PosterGridSkeleton columns={layout.columns} cardWidth={layout.cardWidth} />;
  }

  if (isError) {
    return (
      <EmptyState
        className={className}
        title={errorTitle}
        description={errorMessage(error, TEXTS.common.backendUnavailable)}
        action={<Button onPress={onRetry}>{TEXTS.common.retry}</Button>}
      />
    );
  }

  if (hasActiveFilters) {
    return (
      <EmptyState
        className={className}
        title={TEXTS.library.emptyFilteredTitle}
        description={TEXTS.library.emptyFilteredDescription}
        action={
          <Button variant="secondary" onPress={onClearFilters}>
            {TEXTS.library.clearFilters}
          </Button>
        }
      />
    );
  }

  return <EmptyState className={className} title={emptyTitle} description={emptyDescription} />;
}
