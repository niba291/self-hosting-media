import { View, type ViewProps } from "react-native";
import { cn } from "@/utils/cn";

export type CardProps = ViewProps;

export function Card({ className, children, ...props }: CardProps) {
  return (
    <View
      className={cn(
        "rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900",
        className,
      )}
      {...props}
    >
      {children}
    </View>
  );
}
