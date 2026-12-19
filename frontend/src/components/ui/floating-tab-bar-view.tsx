import { BlurView } from "expo-blur";
import { useEffect } from "react";
import { Keyboard, Platform, Pressable, Text } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import Animated, { Easing, useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";
import { COLORS } from "@/config/theme";
import { useSystemDark } from "@/hooks/use-system-dark";
import type { FloatingTabBarViewProps } from "@/interfaces";

export function FloatingTabBarView({ items, blurTargetRef }: FloatingTabBarViewProps) {
  const insets = useSafeAreaInsets();
  const isDark = useSystemDark();
  const translateY = useSharedValue(0);

  useEffect(() => {
    const hiddenOffset = 84 + insets.bottom;
    const show = () => {
      translateY.value = withTiming(0, { duration: 220, easing: Easing.out(Easing.cubic) });
    };
    const hide = () => {
      translateY.value = withTiming(hiddenOffset, { duration: 220, easing: Easing.out(Easing.cubic) });
    };
    const subs = [
      Keyboard.addListener("keyboardWillShow", hide),
      Keyboard.addListener("keyboardDidShow", hide),
      Keyboard.addListener("keyboardWillHide", show),
      Keyboard.addListener("keyboardDidHide", show),
    ];
    return () => subs.forEach((sub) => sub.remove());
  }, [insets.bottom, translateY]);

  const barStyle = useAnimatedStyle(() => ({
    transform: [{ translateY: translateY.value }],
  }));

  const activeColor = isDark ? "#60a5fa" : "#2563eb";
  const inactiveColor = isDark ? "#a3a3a3" : COLORS.muted;

  return (
    <Animated.View
      style={[
        {
          position: "absolute",
          left: 24,
          right: 24,
          bottom: insets.bottom + 12,
          height: 60,
          borderRadius: 30,
          borderWidth: 1,
          borderColor: isDark ? "rgba(255,255,255,0.14)" : "rgba(0,0,0,0.08)",
          shadowColor: "#000000",
          shadowOpacity: 0.12,
          shadowRadius: 12,
          shadowOffset: { width: 0, height: 4 },
          elevation: 8,
          flexDirection: "row",
          alignItems: "center",
          paddingHorizontal: 8,
        },
        barStyle,
      ]}
    >
      <BlurView
        intensity={60}
        tint={isDark ? "dark" : "light"}
        {...(Platform.OS === "android"
          ? { blurMethod: "dimezisBlurViewSdk31Plus" as const, blurTarget: blurTargetRef }
          : {})}
        style={{
          position: "absolute",
          top: 0,
          left: 0,
          right: 0,
          bottom: 0,
          borderRadius: 30,
          overflow: "hidden",
        }}
      />
      {items.map((item) => {
        const color = item.active ? activeColor : inactiveColor;
        return (
          <Pressable
            key={item.key}
            accessibilityRole="tab"
            accessibilityState={{ selected: item.active }}
            accessibilityLabel={item.title}
            onPress={item.onPress}
            style={{ flex: 1, alignItems: "center", justifyContent: "center", gap: 2 }}
          >
            {item.icon(color)}
            <Text style={{ fontSize: 11, fontWeight: "600", color }}>{item.title}</Text>
          </Pressable>
        );
      })}
    </Animated.View>
  );
}
