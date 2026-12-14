import { Tabs } from "expo-router/js-tabs";
import { useColorScheme } from "nativewind";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { TEXTS } from "@/config/texts";
import { Icon, type IconName } from "@/components/ui/icon";

interface TabIconProps {
  name: IconName;
  color: string;
}

function TabIcon({ name, color }: TabIconProps) {
  return <Icon name={name} size={24} color={color} />;
}

export default function TabsLayout() {
  const { colorScheme } = useColorScheme();
  const isDark = colorScheme === "dark";
  const insets = useSafeAreaInsets();

  return (
    <Tabs
      screenOptions={{
        headerShown: false,
        tabBarActiveTintColor: isDark ? "#60a5fa" : "#2563eb",
        tabBarInactiveTintColor: isDark ? "#a3a3a3" : "#737373",
        tabBarLabelStyle: { fontSize: 11, fontWeight: "600" },
        tabBarStyle: {
          position: "absolute",
          marginHorizontal: 24,
          bottom: insets.bottom,
          height: 60,
          borderRadius: 30,
          backgroundColor: isDark ? "#171717" : "#ffffff",
          borderWidth: 1,
          borderColor: isDark ? "#262626" : "#e5e5e5",
          shadowColor: "#000000",
          shadowOpacity: 0.12,
          shadowRadius: 12,
          shadowOffset: { width: 0, height: 4 },
          elevation: 8,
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
          tabBarIcon: ({ color }) => (
            <TabIcon name="library" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
      <Tabs.Screen
        name="shorts"
        options={{
          title: TEXTS.tabs.shorts,
          tabBarIcon: ({ color }) => (
            <TabIcon name="shorts" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
      <Tabs.Screen
        name="settings"
        options={{
          title: TEXTS.tabs.settings,
          tabBarIcon: ({ color }) => (
            <TabIcon name="settings" color={typeof color === "string" ? color : "#737373"} />
          ),
        }}
      />
    </Tabs>
  );
}
