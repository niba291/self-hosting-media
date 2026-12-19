import { Text, View } from "react-native";
import { TEXTS } from "@/config/texts";
import type { DetailSynopsisProps } from "@/interfaces";

export function DetailSynopsis({ description }: DetailSynopsisProps) {
  return (
    <View className="gap-1">
      <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
        {TEXTS.detail.synopsisLabel}
      </Text>
      <Text className="text-sm leading-5 text-neutral-700 dark:text-neutral-200">
        {description ?? TEXTS.detail.noDescription}
      </Text>
    </View>
  );
}
