import { Tabs } from "expo-router/js-tabs";
import { useColorScheme } from "nativewind";
import { Text } from "react-native";
import { TEXTS } from "@/config/texts";
import { cn } from "@/utils/cn";

interface TabIconProps {
  symbol: string;
  focused: boolean;
}

function TabIcon({ symbol, focused }: TabIconProps) {
  return <Text className={cn("text-lg", focused ? "opacity-100" : "opacity-50")}>{symbol}</Text>;
}

export default function TabsLayout() {
  const { colorScheme } = useColorScheme();
  const isDark = colorScheme === "dark";

  return (
    <Tabs
      screenOptions={{
        headerShown: false,
        tabBarActiveTintColor: isDark ? "#60a5fa" : "#2563eb",
        tabBarInactiveTintColor: isDark ? "#a3a3a3" : "#737373",
        tabBarLabelStyle: { fontSize: 11, fontWeight: "600" },
        tabBarStyle: {
          backgroundColor: isDark ? "#0a0a0a" : "#ffffff",
          borderTopColor: isDark ? "#262626" : "#e5e5e5",
        },
        sceneStyle: {
          backgroundColor: isDark ? "#0a0a0a" : "#fafafa",
        },
      }}
    >
      <Tabs.Screen
        name="index"
        options={{
          title: TEXTS.tabs.library,
          tabBarIcon: ({ focused }) => <TabIcon symbol="🎬" focused={focused} />,
        }}
      />
      <Tabs.Screen
        name="shorts"
        options={{
          title: TEXTS.tabs.shorts,
          tabBarIcon: ({ focused }) => <TabIcon symbol="⚡" focused={focused} />,
        }}
      />
      <Tabs.Screen
        name="settings"
        options={{
          title: TEXTS.tabs.settings,
          tabBarIcon: ({ focused }) => <TabIcon symbol="⚙️" focused={focused} />,
        }}
      />
    </Tabs>
  );
}
