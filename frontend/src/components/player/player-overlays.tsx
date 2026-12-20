import { Image } from "expo-image";
import { ActivityIndicator, Text, View } from "react-native";
import { RetryActions } from "@/components/ui/error-state";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { PlayerErrorOverlayProps, PlayerPosterOverlayProps } from "@/interfaces";
import { mediaThumbnailUrl } from "@/api";

export function PlayerPosterOverlay({ id, title, showLoading }: PlayerPosterOverlayProps) {
  const { white } = useTheme();

  return (
    <View pointerEvents="none" className="absolute bottom-0 left-0 right-0 top-0">
      <Image
        source={{ uri: mediaThumbnailUrl(id) }}
        style={{ width: "100%", height: "100%" }}
        contentFit="cover"
        transition={200}
        accessibilityLabel={title ? TEXTS.player.coverOf(title) : TEXTS.player.cover}
      />
      {showLoading ? (
        <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center gap-2 bg-neutral-950/40">
          <ActivityIndicator size="large" color={white} />
          <Text className="text-sm font-medium text-white">{TEXTS.player.loadingVideo}</Text>
        </View>
      ) : null}
    </View>
  );
}

export function PlayerErrorOverlay({
  playerError,
  isRetrying,
  onRetry,
  onClose,
}: PlayerErrorOverlayProps) {
  return (
    <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center gap-3 bg-black/60 p-4">
      <Text className="text-center text-base font-semibold text-white">
        {TEXTS.player.playErrorTitle}
      </Text>
      <Text numberOfLines={3} className="text-center text-sm text-neutral-200">
        {playerError}
      </Text>
      <RetryActions size="sm" onRetry={onRetry} retryLoading={isRetrying} onBack={onClose} />
    </View>
  );
}
