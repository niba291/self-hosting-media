import { Text } from "react-native";
import type { SectionTitleProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function SectionTitle({ children, className }: SectionTitleProps) {
  return (
    <Text className={cn("text-base font-semibold text-neutral-900 dark:text-neutral-100", className)}>
      {children}
    </Text>
  );
}
