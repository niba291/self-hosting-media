import { Pressable, Text } from "react-native";
import type { ChipProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function Chip({ label, selected = false, disabled, className, ...props }: ChipProps) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ selected, disabled: Boolean(disabled) }}
      disabled={disabled}
      className={cn(
        "rounded-full border px-3 py-1.5",
        selected
          ? "border-neutral-900 bg-neutral-900 dark:border-neutral-100 dark:bg-neutral-100"
          : "border-neutral-300 bg-transparent active:bg-neutral-100 dark:border-neutral-700 dark:active:bg-neutral-800",
        disabled && "opacity-50",
        className,
      )}
      {...props}
    >
      <Text
        className={cn(
          "text-sm font-medium",
          selected ? "text-white dark:text-neutral-900" : "text-neutral-700 dark:text-neutral-300",
        )}
      >
        {label}
      </Text>
    </Pressable>
  );
}
