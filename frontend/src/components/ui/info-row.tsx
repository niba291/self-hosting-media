import { Text, View } from "react-native";
import type { InfoRowProps } from "@/interfaces";

export function InfoRow({ label, value }: InfoRowProps) {
  return (
    <View className="flex-row items-start justify-between gap-3">
      <Text className="text-sm text-neutral-600 dark:text-neutral-400">{label}</Text>
      <Text className="flex-1 text-right text-sm font-medium text-neutral-900 dark:text-neutral-100">
        {value}
      </Text>
    </View>
  );
}
