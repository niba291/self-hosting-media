import { View } from "react-native";
import type { ProgressBarProps } from "@/interfaces";
import { cn } from "@/utils/cn";
import { clampProgress } from "@/utils/media";

export function ProgressBar({
  progressPct,
  trackClassName,
  fillClassName,
}: ProgressBarProps) {
  const progress = clampProgress(progressPct);

  return (
    <View className={cn("overflow-hidden", trackClassName)}>
      <View
        className={cn("h-full bg-blue-500", fillClassName)}
        style={{ width: `${progress}%` }}
      />
    </View>
  );
}
