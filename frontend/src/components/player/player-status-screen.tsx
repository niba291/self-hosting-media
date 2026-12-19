import type { ReactNode } from "react";
import { ActivityIndicator, Pressable, Text, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { StatusBar } from "expo-status-bar";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";

export interface PlayerStatusScreenProps {
  title: string;
  description?: string;
  action?: ReactNode;
  loading?: boolean;
  onClose: () => void;
}

export function PlayerStatusScreen({
  title,
  description,
  action,
  loading = false,
  onClose,
}: PlayerStatusScreenProps) {
  const insets = useSafeAreaInsets();

  return (
    <View className="flex-1 items-center justify-center gap-3 bg-black px-6">
      <StatusBar hidden />
      {loading ? <ActivityIndicator size="large" color="#ffffff" /> : null}
      <Text className="text-center text-lg font-semibold text-white">{title}</Text>
      {description ? <Text className="text-center text-sm text-neutral-300">{description}</Text> : null}
      {action ? <View className="mt-2">{action}</View> : null}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.exitFullscreen}
        onPress={onClose}
        className="absolute left-4 h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
        style={{ top: insets.top + 8 }}
      >
        <Icon name="arrow-left" size={26} color="#ffffff" />
      </Pressable>
    </View>
  );
}
