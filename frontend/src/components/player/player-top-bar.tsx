import { Pressable, Text, View } from "react-native";
import { FadeGradient } from "@/components/media/artwork";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { PlayerTopBarProps } from "@/interfaces";

export function PlayerTopBar({
  title,
  isLandscape,
  isDesktop,
  topInset,
  leftInset,
  rightInset,
  scrimHeight,
  onClose,
  onRotatePress,
  onFullscreenPress,
}: PlayerTopBarProps) {
  const { white, textShadow } = useTheme();

  return (
    <>
      <View
        pointerEvents="none"
        className="absolute left-0 right-0 top-0"
        style={{ height: scrimHeight }}
      >
        <FadeGradient direction="up" start="0" opacity={0.6} />
      </View>
      <View
        pointerEvents="box-none"
        className="absolute left-0 right-0 top-0 flex-row items-center gap-1"
        style={{
          paddingTop: topInset + 4,
          paddingLeft: Math.max(4, leftInset),
          paddingRight: Math.max(16, rightInset),
        }}
      >
        {onClose ? (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={TEXTS.player.exitFullscreen}
            onPress={onClose}
            className="h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
          >
            <Icon name="arrow-left" size={26} color={white} />
          </Pressable>
        ) : null}
        {title ? (
          <View pointerEvents="none" className="flex-1">
            <Text numberOfLines={1} className="text-base font-medium text-white" style={textShadow}>
              {title}
            </Text>
          </View>
        ) : (
          <View pointerEvents="none" className="flex-1" />
        )}
        {isDesktop ? (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={TEXTS.player.fullscreen}
            onPress={onFullscreenPress}
            className="h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
          >
            <Icon name="fullscreen" size={26} color={white} />
          </Pressable>
        ) : (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={
              isLandscape ? TEXTS.player.rotateToPortrait : TEXTS.player.rotateToLandscape
            }
            onPress={onRotatePress}
            className="h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
          >
            <Icon name="screen-rotation" size={26} color={white} />
          </Pressable>
        )}
      </View>
    </>
  );
}
