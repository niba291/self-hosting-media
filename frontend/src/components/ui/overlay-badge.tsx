import { Text, View } from "react-native";
import type { OverlayBadgeProps } from "@/interfaces";
import { cn } from "@/utils/cn";

const TONES = {
  dark: "bg-neutral-950/70",
  blue: "bg-primary-overlay",
} as const;

const SHAPES = {
  rounded: "rounded-md",
  pill: "rounded-full",
} as const;

const SIZES = {
  sm: "px-1.5 py-0.5",
  md: "px-2 py-0.5",
} as const;

const TEXT_SIZES = {
  sm: "text-[10px]",
  md: "text-[11px]",
} as const;

export function OverlayBadge({
  label,
  tone = "dark",
  shape = "rounded",
  size = "sm",
  className,
}: OverlayBadgeProps) {
  return (
    <View className={cn(SHAPES[shape], TONES[tone], SIZES[size], className)}>
      <Text className={cn("font-semibold text-white", TEXT_SIZES[size])}>{label}</Text>
    </View>
  );
}
