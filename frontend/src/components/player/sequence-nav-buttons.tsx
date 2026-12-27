import { Pressable, View } from "react-native";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { SequenceNavButtonsProps } from "@/interfaces";

export function SequenceNavButtons({
  canGoPrev = true,
  canGoNext = true,
  onPrev,
  onNext,
}: SequenceNavButtonsProps) {
  const { white, mediaDisabled } = useTheme();

  return (
    <View pointerEvents="box-none" className="flex-col items-center gap-2">
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.previousVideo}
        disabled={!canGoPrev}
        onPress={onPrev}
        className="h-10 w-10 items-center justify-center rounded-full"
      >
        <Icon
          name="arrow-up"
          size={22}
          color={canGoPrev ? white : mediaDisabled}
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
          name="arrow-down"
          size={22}
          color={canGoNext ? white : mediaDisabled}
        />
      </Pressable>
    </View>
  );
}
