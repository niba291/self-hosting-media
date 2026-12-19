import { useColorScheme } from "nativewind";
import { Pressable } from "react-native";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";

export interface DetailBackButtonProps {
  onPress: () => void;
}

export function DetailBackButton({ onPress }: DetailBackButtonProps) {
  const { colorScheme } = useColorScheme();
  const isDark = colorScheme === "dark";

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={TEXTS.common.back}
      onPress={onPress}
      className="h-10 w-10 items-center justify-center rounded-full border border-white/40 bg-white/60 backdrop-blur-sm active:opacity-80 dark:border-white/20 dark:bg-neutral-900/60"
    >
      <Icon name="arrow-left" size={20} color={isDark ? "#a3a3a3" : "#737373"} />
    </Pressable>
  );
}
