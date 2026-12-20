import { Pressable } from "react-native";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { DetailBackButtonProps } from "@/interfaces";

export function DetailBackButton({ onPress }: DetailBackButtonProps) {
  const { muted } = useTheme();

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={TEXTS.common.back}
      onPress={onPress}
      className="h-10 w-10 items-center justify-center rounded-full border border-white/40 bg-white/60 backdrop-blur-sm active:opacity-80 dark:border-white/20 dark:bg-neutral-900/60"
    >
      <Icon name="arrow-left" size={20} color={muted} />
    </Pressable>
  );
}
