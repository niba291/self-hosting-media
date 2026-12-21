import { useState } from "react";
import { Pressable, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { SIDEBAR_WIDTH } from "@/context/sidebar-layout";
import { useTheme } from "@/hooks/use-theme";
import type { WebSidebarProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function WebSidebar({
  state,
  descriptors,
  emitter,
  navigateToTab,
}: WebSidebarProps) {
  const insets = useSafeAreaInsets();
  const { active: activeColor, mutedIcon: inactiveColor, tabBorder } = useTheme();
  const [hoveredKey, setHoveredKey] = useState<string | null>(null);

  return (
    <View
      className="items-center bg-neutral-50 dark:bg-neutral-950"
      style={{
        position: "absolute",
        top: 0,
        bottom: 0,
        left: 0,
        width: SIDEBAR_WIDTH,
        zIndex: 10,
        paddingTop: insets.top + 20,
        paddingBottom: insets.bottom + 20,
        paddingHorizontal: 14,
        borderRightWidth: 1,
        borderRightColor: tabBorder,
      }}
    >
      <View className="gap-2">
        {state.routes.map((route, index) => {
          const { options } = descriptors[route.key];
          const isFocused = state.index === index;
          const isHovered = hoveredKey === route.key;
          const color = isFocused ? activeColor : inactiveColor;
          const title = options.title ?? route.name;

          return (
            <Pressable
              key={route.key}
              accessibilityRole="tab"
              accessibilityState={{ selected: isFocused }}
              accessibilityLabel={title}
              onHoverIn={() => setHoveredKey(route.key)}
              onHoverOut={() => setHoveredKey((current) => (current === route.key ? null : current))}
              onPress={() => {
                const event = emitter.emit({
                  type: "tabPress",
                  target: route.key,
                  canPreventDefault: true,
                });
                if (!isFocused && !event.defaultPrevented) {
                  navigateToTab(route.key);
                }
              }}
              className={cn(
                "h-11 w-11 items-center justify-center rounded-xl active:bg-neutral-200/70 dark:active:bg-neutral-800/70",
                isFocused
                  ? "bg-blue-500/10 active:bg-blue-500/15 dark:active:bg-blue-500/15"
                  : isHovered
                    ? "bg-neutral-200/60 dark:bg-neutral-800/60"
                    : null,
              )}
            >
              {options.tabBarIcon?.({ color, focused: isFocused })}
            </Pressable>
          );
        })}
      </View>
    </View>
  );
}
