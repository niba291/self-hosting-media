import type { ReactNode } from "react";
import { Text, View } from "react-native";
import { cn } from "@/utils/cn";

export interface EmptyStateProps {
  title: string;
  description?: string;
  action?: ReactNode;
  className?: string;
}

export function EmptyState({ title, description, action, className }: EmptyStateProps) {
  return (
    <View
      className={cn(
        "items-center justify-center gap-2 rounded-xl border border-dashed border-neutral-300 px-6 py-10 dark:border-neutral-700",
        className,
      )}
    >
      <Text className="text-center text-base font-semibold text-neutral-900 dark:text-neutral-100">{title}</Text>
      {description ? (
        <Text className="text-center text-sm text-neutral-600 dark:text-neutral-400">{description}</Text>
      ) : null}
      {action ? <View className="mt-2">{action}</View> : null}
    </View>
  );
}
