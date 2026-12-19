import { View } from "react-native";
import { ErrorState } from "@/components/ui/error-state";
import { TEXTS } from "@/config/texts";
import type { ShortsErrorStateProps } from "@/interfaces";

export function ShortsErrorState({ description, onRetry }: ShortsErrorStateProps) {
  return (
    <View className="flex-1 items-center justify-center px-4">
      <ErrorState title={TEXTS.shorts.loadErrorTitle} description={description} onRetry={onRetry} />
    </View>
  );
}
