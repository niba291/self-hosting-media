import { createContext, useContext, useEffect, useMemo, type ReactNode } from "react";
import { vars, useColorScheme } from "nativewind";
import { Platform, type TextStyle, View } from "react-native";
import { themeVariablesFor, type ThemeVariables } from "@/config/theme-colors";
import { useAppPreferences } from "@/context/app-preferences";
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

function AppThemeValuesProvider({ children }: { children: ReactNode }) {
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

  if (Platform.OS === "web") {
    return <AppThemeContext.Provider value={value}>{children}</AppThemeContext.Provider>;
  }

  return (
    <AppThemeContext.Provider value={value}>
      <View style={{ flex: 1, backgroundColor: background }}>{children}</View>
    </AppThemeContext.Provider>
  );
}

function applyWebThemeVariables(variables: ThemeVariables) {
  if (Platform.OS !== "web" || typeof document === "undefined") {
    return;
  }
  const rootStyle = document.documentElement.style;
  for (const [name, value] of Object.entries(variables)) {
    rootStyle.setProperty(name, value);
  }
}

export function AppThemeProvider({ children }: { children: ReactNode }) {
  const { colorScheme } = useColorScheme();
  const { primaryColor } = useAppPreferences();
  const variables = useMemo(
    () => themeVariablesFor(primaryColor, colorScheme === "dark"),
    [primaryColor, colorScheme],
  );

  useEffect(() => {
    applyWebThemeVariables(variables);
  }, [variables]);

  if (Platform.OS === "web") {
    return <AppThemeValuesProvider>{children}</AppThemeValuesProvider>;
  }

  return (
    <View style={[vars(variables), { flex: 1 }]}>
      <AppThemeValuesProvider>{children}</AppThemeValuesProvider>
    </View>
  );
}

export function useTheme(): AppTheme {
  const theme = useContext(AppThemeContext);
  if (!theme) {
    throw new Error("useTheme must be used within AppThemeProvider");
  }
  return theme;
}
