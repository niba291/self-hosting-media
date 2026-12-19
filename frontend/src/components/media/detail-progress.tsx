import { Text, View } from "react-native";
import { ProgressBar } from "@/components/ui/progress-bar";
import { TEXTS } from "@/config/texts";
import type { DetailProgressProps } from "@/interfaces";

export function DetailProgress({ progress }: DetailProgressProps) {
  if (progress <= 0) {
    return null;
  }

  return (
    <View className="gap-1">
      <ProgressBar
        progressPct={progress}
        trackClassName="h-1.5 rounded-full bg-neutral-200 dark:bg-neutral-800"
      />
      <Text className="text-xs text-neutral-500 dark:text-neutral-400">
        {TEXTS.common.percentSeen(progress)}
      </Text>
    </View>
  );
}
