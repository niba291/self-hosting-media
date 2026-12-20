import { createContext, useContext, type ReactNode } from "react";
import { useColorScheme } from "nativewind";
import type { TextStyle } from "react-native";
import { useColorVariable } from "@/hooks/use-color-variable";

export interface AppTheme {
  isDark: boolean;
  background: string;
  accent: string;
  active: string;
  muted: string;
  mutedIcon: string;
  chevron: string;
  icon: string;
  white: string;
  black: string;
  mediaDisabled: string;
  tabBorder: string;
  watched: string;
  watchedOverlay: string;
  favorite: string;
  favoriteOverlay: string;
  dropped: string;
  droppedOverlay: string;
  textShadow: TextStyle;
  shortTextShadow: TextStyle;
}

const TEXT_SHADOW = {
  textShadowOffset: { width: 0, height: 1 },
  textShadowRadius: 4,
} as const;

const AppThemeContext = createContext<AppTheme | null>(null);

export function AppThemeProvider({ children }: { children: ReactNode }) {
  const { colorScheme } = useColorScheme();
  const background = useColorVariable("--background");
  const accent = useColorVariable("--accent");
  const active = useColorVariable("--active");
  const muted = useColorVariable("--muted-foreground");
  const mutedIcon = useColorVariable("--muted");
  const chevron = useColorVariable("--muted-icon");
  const icon = useColorVariable("--icon");
  const white = useColorVariable("--white");
  const black = useColorVariable("--black");
  const mediaDisabled = useColorVariable("--media-disabled");
  const tabBorder = useColorVariable("--tab-border");
  const watched = useColorVariable("--watched");
  const watchedOverlay = useColorVariable("--watched-overlay");
  const favorite = useColorVariable("--favorite");
  const favoriteOverlay = useColorVariable("--favorite-overlay");
  const dropped = useColorVariable("--dropped");
  const droppedOverlay = useColorVariable("--dropped-overlay");
  const textShadowColor = useColorVariable("--text-shadow-color");
  const shortTextShadowColor = useColorVariable("--short-text-shadow-color");

  const value: AppTheme = {
    isDark: colorScheme === "dark",
    background,
    accent,
    active,
    muted,
    mutedIcon,
    chevron,
    icon,
    white,
    black,
    mediaDisabled,
    tabBorder,
    watched,
    watchedOverlay,
    favorite,
    favoriteOverlay,
    dropped,
    droppedOverlay,
    textShadow: { ...TEXT_SHADOW, textShadowColor },
    shortTextShadow: { ...TEXT_SHADOW, textShadowColor: shortTextShadowColor },
  };

  return <AppThemeContext.Provider value={value}>{children}</AppThemeContext.Provider>;
}

export function useTheme(): AppTheme {
  const theme = useContext(AppThemeContext);
  if (!theme) {
    throw new Error("useTheme must be used within AppThemeProvider");
  }
  return theme;
}
