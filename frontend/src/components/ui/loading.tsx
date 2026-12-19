import { ActivityIndicator, Text, View } from "react-native";
import { COLORS } from "@/config/theme";
import { cn } from "@/utils/cn";

import type { LoadingProps } from "@/interfaces";

export function Loading({ message, className }: LoadingProps) {
  return (
    <View className={cn("flex-1 items-center justify-center gap-3 p-6", className)}>
      <ActivityIndicator size="large" color={COLORS.accent} />
      {message ? <Text className="text-center text-sm text-neutral-600 dark:text-neutral-400">{message}</Text> : null}
    </View>
  );
}
