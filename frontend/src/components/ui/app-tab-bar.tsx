import { useRouter } from "expo-router";
import { FloatingTabBarView } from "@/components/ui/floating-tab-bar-view";
import { Icon } from "@/components/ui/icon";
import { TAB_NAV_ITEMS } from "@/config/tabs";
import type { AppTabBarProps } from "@/interfaces";

export function AppTabBar({ activeKey, blurTargetRef }: AppTabBarProps) {
  const router = useRouter();
  const items = TAB_NAV_ITEMS.map((tab) => ({
    key: tab.key,
    title: tab.title,
    active: tab.key === activeKey,
    icon: (color: string) => <Icon name={tab.icon} size={24} color={color} />,
    onPress: () => router.navigate(tab.href),
  }));

  return <FloatingTabBarView items={items} blurTargetRef={blurTargetRef} />;
}
