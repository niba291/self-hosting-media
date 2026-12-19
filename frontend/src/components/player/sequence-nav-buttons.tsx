import { Pressable, View } from "react-native";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import type { SequenceNavButtonsProps } from "@/interfaces";

export function SequenceNavButtons({
  canGoPrev = true,
  canGoNext = true,
  onPrev,
  onNext,
}: SequenceNavButtonsProps) {
  return (
    <View className="flex-row items-center gap-2">
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.previousVideo}
        disabled={!canGoPrev}
        onPress={onPrev}
        className="h-10 w-10 items-center justify-center rounded-full"
      >
        <Icon
          name="chevron-left"
          size={22}
          color={canGoPrev ? COLORS.white : "rgba(255,255,255,0.35)"}
        />
      </Pressable>
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.nextVideo}
        disabled={!canGoNext}
        onPress={onNext}
        className="h-10 w-10 items-center justify-center rounded-full"
      >
        <Icon
          name="chevron-right"
          size={22}
          color={canGoNext ? COLORS.white : "rgba(255,255,255,0.35)"}
        />
      </Pressable>
    </View>
  );
}
