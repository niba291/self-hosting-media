import "@/global.css";

import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { Stack } from "expo-router";
import * as ScreenOrientation from "expo-screen-orientation";
import * as SplashScreen from "expo-splash-screen";
import { StatusBar } from "expo-status-bar";

import { AppPreferencesProvider } from "@/context/app-preferences";
import { AppThemeProvider } from "@/context/app-theme";
import { useImportEvents } from "@/hooks/use-import-events";
import { colorScheme } from "nativewind";
import { useEffect, useState } from "react";
import { Appearance, Platform } from "react-native";

if (Platform.OS !== "web") {
  void SplashScreen.preventAutoHideAsync().catch(() => undefined);
}

function ImportEventsWatcher() {
  useImportEvents();
  return null;
}

export default function RootLayout() {
  useEffect(() => {
    if (Platform.OS === "web") {
      return;
    }
    void ScreenOrientation.lockAsync(ScreenOrientation.OrientationLock.PORTRAIT_UP).catch(
      () => undefined,
    );
  }, []);

  useEffect(() => {
    if (Platform.OS !== "web") {
      return;
    }
    const applyScheme = (scheme: string | null | undefined) => {
      document.documentElement.classList.toggle("dark", scheme === "dark");
      try {
        colorScheme.set(scheme === "dark" ? "dark" : "light");
      } catch {
        return;
      }
    };
    applyScheme(Appearance.getColorScheme());
    const subscription = Appearance.addChangeListener(({ colorScheme: scheme }) => applyScheme(scheme));
    return () => subscription.remove();
  }, []);

  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            staleTime: 30_000,
            retry: 1,
          },
        },
      }),
  );

  return (
    <QueryClientProvider client={queryClient}>
      <AppPreferencesProvider>
        <AppThemeProvider>
          <ImportEventsWatcher />
          <StatusBar style="auto" />
          <Stack screenOptions={{ headerShown: false }} />
        </AppThemeProvider>
      </AppPreferencesProvider>
    </QueryClientProvider>
  );
}
