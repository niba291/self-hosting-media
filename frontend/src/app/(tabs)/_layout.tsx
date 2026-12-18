import { TopTabs, type MaterialTopTabBarProps } from "expo-router/js-top-tabs";
import { BlurTargetView, BlurView } from "expo-blur";
import { useEffect, useMemo, useRef, useState, type ComponentRef, type RefObject } from "react";
import { Appearance, Keyboard, Platform, Pressable, Text, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import Animated, { Easing, useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";
import { TEXTS } from "@/config/texts";
import { TabSwipeContext } from "@/context/tab-swipe";
import { Icon, type IconName } from "@/components/ui/icon";

interface TabIconProps {
  name: IconName;
  color: string;
}

function TabIcon({ name, color }: TabIconProps) {
  return <Icon name={name} size={24} color={color} />;
}

type FloatingTabBarProps = MaterialTopTabBarProps & {
  blurTargetRef?: RefObject<ComponentRef<typeof View> | null>;
};

function useSystemDark() {
  const [isDark, setIsDark] = useState(() => Platform.OS !== "web" && Appearance.getColorScheme() === "dark");
  useEffect(() => {
    const apply = (scheme: string | null | undefined) => setIsDark(scheme === "dark");
    apply(Appearance.getColorScheme());
    const subscription = Appearance.addChangeListener(({ colorScheme: scheme }) => apply(scheme));
    return () => subscription.remove();
  }, []);
  return isDark;
}

function FloatingTabBar({ state, descriptors, emitter, navigateToTab, blurTargetRef }: FloatingTabBarProps) {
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
  const inactiveColor = isDark ? "#a3a3a3" : "#737373";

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
      {state.routes.map((route, index) => {
        const { options } = descriptors[route.key];
        const isFocused = state.index === index;
        const color = isFocused ? activeColor : inactiveColor;
        return (
          <Pressable
            key={route.key}
            accessibilityRole="tab"
            accessibilityState={{ selected: isFocused }}
            accessibilityLabel={options.title}
            onPress={() => {
              const event = emitter.emit({ type: "tabPress", target: route.key, canPreventDefault: true });
              if (!isFocused && !event.defaultPrevented) {
                navigateToTab(route.key);
              }
            }}
            style={{ flex: 1, alignItems: "center", justifyContent: "center", gap: 2 }}
          >
            {options.tabBarIcon?.({ color, focused: isFocused })}
            <Text style={{ fontSize: 11, fontWeight: "600", color }}>{options.title}</Text>
          </Pressable>
        );
      })}
    </Animated.View>
  );
}

export default function TabsLayout() {
  const isDark = useSystemDark();
  const blurTargetRef = useRef<ComponentRef<typeof View>>(null);
  const [shortsScrubbing, setShortsScrubbing] = useState(false);
  const tabSwipeValue = useMemo(() => ({ setShortsScrubbing }), []);

  return (
    <BlurTargetView ref={blurTargetRef} style={{ flex: 1 }}>
    <TabSwipeContext.Provider value={tabSwipeValue}>
    <TopTabs
      tabBarPosition="bottom"
      tabBar={(props) => <FloatingTabBar {...props} blurTargetRef={blurTargetRef} />}
      screenOptions={({ route }) => ({
        swipeEnabled: !(route.name === "shorts" && shortsScrubbing),
        sceneStyle: {
          backgroundColor: isDark ? "#0a0a0a" : "#fafafa",
        },
      })}
    >
      <TopTabs.Screen
        name="index"
        options={{
          title: TEXTS.tabs.home,
          tabBarIcon: ({ color }) => (
            <TabIcon name="movie" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
      <TopTabs.Screen
        name="favorites"
        options={{
          title: TEXTS.tabs.favorites,
          tabBarIcon: ({ color }) => (
            <TabIcon name="heart-outline" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
      <TopTabs.Screen
        name="library"
        options={{
          title: TEXTS.tabs.library,
          tabBarIcon: ({ color }) => (
            <TabIcon name="library" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
      <TopTabs.Screen
        name="shorts"
        options={{
          title: TEXTS.tabs.shorts,
          tabBarIcon: ({ color }) => (
            <TabIcon name="shorts" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
      <TopTabs.Screen
        name="settings"
        options={{
          title: TEXTS.tabs.settings,
          tabBarIcon: ({ color }) => (
            <TabIcon name="settings" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
    </TopTabs>
    </TabSwipeContext.Provider>
    </BlurTargetView>
  );
}
