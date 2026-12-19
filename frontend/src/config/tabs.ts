import { TEXTS } from "@/config/texts";
import type { IconName } from "@/interfaces";

export interface TabNavItem {
  key: string;
  href: "/" | "/favorites" | "/library" | "/shorts" | "/settings";
  title: string;
  icon: IconName;
}

export const TAB_NAV_ITEMS: TabNavItem[] = [
  { key: "home", href: "/", title: TEXTS.tabs.home, icon: "movie" },
  { key: "favorites", href: "/favorites", title: TEXTS.tabs.favorites, icon: "heart-outline" },
  { key: "library", href: "/library", title: TEXTS.tabs.library, icon: "library" },
  { key: "shorts", href: "/shorts", title: TEXTS.tabs.shorts, icon: "shorts" },
  { key: "settings", href: "/settings", title: TEXTS.tabs.settings, icon: "settings" },
];
