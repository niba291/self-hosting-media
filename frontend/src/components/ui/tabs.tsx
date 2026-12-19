import { Pressable, Text, View } from "react-native";
import type { TabsProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function Tabs<T extends string>({ tabs, value, onChange, className }: TabsProps<T>) {
  return (
    <View className={cn("w-full flex-row", className)}>
      {tabs.map((tab) => {
        const selected = tab.value === value;
        return (
          <Pressable
            key={tab.value}
            accessibilityRole="button"
            accessibilityState={{ selected }}
            onPress={() => onChange(tab.value)}
            className={cn(
              "flex-1 items-center justify-center border-b-2 px-3 py-2 active:bg-blue-50 dark:active:bg-neutral-800",
              selected
                ? "border-b-blue-500"
                : "border-b-neutral-300 dark:border-b-neutral-700",
            )}
          >
            <Text
              className={cn(
                "text-sm font-semibold",
                selected ? "text-blue-500" : "text-neutral-700 dark:text-neutral-300",
              )}
            >
              {tab.label}
            </Text>
          </Pressable>
        );
      })}
    </View>
  );
}
