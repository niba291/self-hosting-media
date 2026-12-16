import { useFocusEffect } from "expo-router";
import { useCallback, type ReactNode } from "react";
import Animated, { Easing, useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";

const ENTER_DURATION_MS = 340;
const ENTER_TRANSLATE_X = 12;
const ENTER_EASING = Easing.out(Easing.cubic);

export function AnimatedScreen({ children }: { children: ReactNode }) {
  const opacity = useSharedValue(0);
  const translateX = useSharedValue(ENTER_TRANSLATE_X);

  useFocusEffect(
    useCallback(() => {
      opacity.value = 0;
      translateX.value = ENTER_TRANSLATE_X;
      opacity.value = withTiming(1, { duration: ENTER_DURATION_MS, easing: ENTER_EASING });
      translateX.value = withTiming(0, { duration: ENTER_DURATION_MS, easing: ENTER_EASING });
    }, [opacity, translateX]),
  );

  const style = useAnimatedStyle(() => {
    if (opacity.value === 1 && translateX.value === 0) {
      return {};
    }
    return {
      opacity: opacity.value,
      transform: [{ translateX: translateX.value }],
    };
  });

  return <Animated.View style={[{ flex: 1 }, style]}>{children}</Animated.View>;
}
