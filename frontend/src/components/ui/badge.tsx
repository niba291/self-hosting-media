import { Text, View } from "react-native";

export interface BadgeProps {
  label: string;
}

export function Badge({ label }: BadgeProps) {
  return (
    <View className="rounded-md bg-neutral-200 px-2 py-0.5 dark:bg-neutral-800">
      <Text className="text-xs font-semibold text-neutral-700 dark:text-neutral-200">{label}</Text>
    </View>
  );
}
