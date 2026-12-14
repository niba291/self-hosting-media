import { ActivityIndicator, Text, View } from "react-native";
import { cn } from "@/utils/cn";

export interface LoadingProps {
  message?: string;
  className?: string;
}

export function Loading({ message, className }: LoadingProps) {
  return (
    <View className={cn("flex-1 items-center justify-center gap-3 p-6", className)}>
      <ActivityIndicator size="large" color="#3b82f6" />
      {message ? <Text className="text-center text-sm text-neutral-600 dark:text-neutral-400">{message}</Text> : null}
    </View>
  );
}
