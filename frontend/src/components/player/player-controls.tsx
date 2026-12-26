import { useEffect, useRef, useState } from "react";
import { Pressable, Text, View } from "react-native";
import Animated, {
  Easing,
  useAnimatedStyle,
  useSharedValue,
  withSequence,
  withTiming,
} from "react-native-reanimated";
import { FadeGradient } from "@/components/media/artwork";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type {
  MediaProgressBarProps,
  PlayerBottomScrimProps,
  PlayerCenterButtonProps,
  SeekFeedbackProps,
} from "@/interfaces";

export function PlayerBottomScrim({ height }: PlayerBottomScrimProps) {
  return (
    <View pointerEvents="none" className="absolute bottom-0 left-0 right-0" style={{ height }}>
      <FadeGradient start="0" opacity={0.92} />
    </View>
  );
}

export const SEEK_SECONDS = 10;

export function PlayerCenterButton({ isPlaying, accessibilityLabel, onPress }: PlayerCenterButtonProps) {
  const { white } = useTheme();

  return (
    <View
      pointerEvents="box-none"
      className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center"
    >
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={accessibilityLabel}
        onPress={onPress}
        className="h-20 w-20 items-center justify-center rounded-full bg-black/45 active:bg-black/65"
      >
        <View style={isPlaying ? undefined : { marginLeft: 3 }}>
          <Icon name={isPlaying ? "pause" : "play"} size={42} color={white} />
        </View>
      </Pressable>
    </View>
  );
}


export function FavoriteFeedback() {
  const { favoriteOverlay } = useTheme();
  const scale = useSharedValue(0.35);
  const opacity = useSharedValue(0);

  useEffect(() => {
    scale.value = withSequence(
      withTiming(1.25, { duration: 150, easing: Easing.out(Easing.cubic) }),
      withTiming(1, { duration: 110, easing: Easing.out(Easing.cubic) }),
    );
    opacity.value = withSequence(
      withTiming(1, { duration: 100 }),
      withTiming(1, { duration: 320 }),
      withTiming(0, { duration: 140 }),
    );
  }, [opacity, scale]);

  const animatedStyle = useAnimatedStyle(() => ({
    opacity: opacity.value,
    transform: [{ scale: scale.value }],
  }));

  return (
    <View
      pointerEvents="none"
      className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center"
    >
      <Animated.View style={animatedStyle}>
        <Icon name="heart" size={104} color={favoriteOverlay} />
      </Animated.View>
    </View>
  );
}

export function SeekFeedback({ side }: SeekFeedbackProps) {
  const { white } = useTheme();

  return (
    <View
      pointerEvents="none"
      className={`absolute top-1/2 items-center gap-1 ${
        side === "left" ? "left-10" : "right-10"
      }`}
      style={{ marginTop: -32 }}
    >
      <View className="h-14 w-14 items-center justify-center rounded-full bg-black/50">
        <Icon
          name={side === "left" ? "rotate-ccw" : "rotate-cw"}
          size={30}
          color={white}
        />
      </View>
      <Text className="text-xs font-semibold text-white">{TEXTS.player.seekSeconds(SEEK_SECONDS)}</Text>
    </View>
  );
}


export function MediaProgressBar({
  progressPct,
  color,
  accessibilityLabel,
  accessibilityText,
  onScrubStart,
  onScrubMove,
  onScrubEnd,
  onSeekBy,
}: MediaProgressBarProps) {
  const widthRef = useRef(0);
  const [dragging, setDragging] = useState(false);

  const fractionFromLocation = (locationX: number): number | null => {
    const width = widthRef.current;
    if (!(width > 0)) {
      return null;
    }
    return Math.min(Math.max(locationX / width, 0), 1);
  };

  return (
    <View
      accessibilityRole="adjustable"
      accessibilityLabel={accessibilityLabel}
      accessibilityValue={{
        min: 0,
        max: 100,
        now: Math.round(progressPct),
        text: accessibilityText,
      }}
      onAccessibilityAction={(event) => {
        const action = event.nativeEvent.actionName;
        if (action === "increment") {
          onSeekBy(SEEK_SECONDS);
        } else if (action === "decrement") {
          onSeekBy(-SEEK_SECONDS);
        }
      }}
      onLayout={(event) => {
        widthRef.current = event.nativeEvent.layout.width;
      }}
      className="h-6 w-full justify-center"
      onStartShouldSetResponder={() => true}
      onStartShouldSetResponderCapture={() => true}
      onMoveShouldSetResponder={() => true}
      onResponderGrant={(event) => {
        const fraction = fractionFromLocation(event.nativeEvent.locationX);
        if (fraction !== null) {
          setDragging(true);
          onScrubStart(fraction);
        }
      }}
      onResponderMove={(event) => {
        const fraction = fractionFromLocation(event.nativeEvent.locationX);
        if (fraction !== null) {
          onScrubMove(fraction);
        }
      }}
      onResponderRelease={() => {
        setDragging(false);
        onScrubEnd();
      }}
      onResponderTerminate={() => {
        setDragging(false);
        onScrubEnd();
      }}
      onResponderTerminationRequest={() => false}
    >
      <View
        className="w-full overflow-hidden rounded-full bg-white/30"
        style={{ height: dragging ? 5 : 3 }}
      >
        <View
          className="h-full rounded-full"
          style={{ width: `${progressPct}%`, backgroundColor: color }}
        />
      </View>
      {dragging ? (
        <View
          pointerEvents="none"
          className="absolute h-3.5 w-3.5 rounded-full"
          style={{ left: `${progressPct}%`, marginLeft: -7, top: 5, backgroundColor: color }}
        />
      ) : null}
    </View>
  );
}
