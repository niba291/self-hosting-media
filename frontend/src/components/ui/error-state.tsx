import { Text, View } from "react-native";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { TEXTS } from "@/config/texts";
import type { ErrorStateProps, RetryActionsProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function RetryActions({
  onRetry,
  retryLoading = false,
  onBack,
  retryVariant = "primary",
  size = "md",
}: RetryActionsProps) {
  return (
    <View className="flex-row gap-2">
      <Button
        variant={retryVariant}
        size={size}
        onPress={onRetry}
        loading={retryLoading}
        disabled={retryLoading}
      >
        {TEXTS.common.retry}
      </Button>
      {onBack ? (
        <Button variant="secondary" size={size} onPress={onBack}>
          {TEXTS.common.back}
        </Button>
      ) : null}
    </View>
  );
}

export function ErrorState({
  title,
  description,
  onRetry,
  retryLoading = false,
  onBack,
  variant = "empty",
  className,
}: ErrorStateProps) {
  if (variant === "inline") {
    return (
      <View className={cn("gap-3", className)}>
        <Text className="text-sm font-medium text-red-600 dark:text-red-400">{title}</Text>
        <Text className="text-sm text-red-600 dark:text-red-400">{description}</Text>
        <RetryActions
          onRetry={onRetry}
          retryLoading={retryLoading}
          onBack={onBack}
          retryVariant="secondary"
        />
      </View>
    );
  }

  return (
    <EmptyState
      className={className}
      title={title}
      description={description}
      action={
        <RetryActions onRetry={onRetry} retryLoading={retryLoading} onBack={onBack} />
      }
    />
  );
}
