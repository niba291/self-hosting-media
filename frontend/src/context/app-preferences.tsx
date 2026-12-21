import AsyncStorage from "@react-native-async-storage/async-storage";
import * as SplashScreen from "expo-splash-screen";
import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { Platform } from "react-native";
import { DEFAULT_API_URL, normalizeApiUrl, setApiUrl } from "@/config/env";
import { DEFAULT_THEME_COLOR, isThemeColorId } from "@/config/theme-colors";
import type { AppPreferencesValue, ThemeColorId } from "@/interfaces";

const SERVER_URL_STORAGE_KEY = "self-hosting-media.serverUrl";
const PRIMARY_COLOR_STORAGE_KEY = "self-hosting-media.primaryColor";

const AppPreferencesContext = createContext<AppPreferencesValue | null>(null);

export function AppPreferencesProvider({ children }: { children: ReactNode }) {
  const [shuffleShorts, setShuffleShorts] = useState(true);
  const [excludedContainerIds, setExcludedContainerIds] = useState<number[]>([]);
  const [serverUrl, setServerUrl] = useState(DEFAULT_API_URL);
  const [primaryColor, setPrimaryColorState] = useState<ThemeColorId>(DEFAULT_THEME_COLOR);
  const [hydrated, setHydrated] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setApiUrl(DEFAULT_API_URL);

    const hydrate = async () => {
      try {
        const [storedUrl, storedColor] = await Promise.all([
          AsyncStorage.getItem(SERVER_URL_STORAGE_KEY),
          AsyncStorage.getItem(PRIMARY_COLOR_STORAGE_KEY),
        ]);
        if (cancelled) {
          return;
        }
        if (isThemeColorId(storedColor)) {
          setPrimaryColorState(storedColor);
        }
        if (storedUrl === null) {
          return;
        }
        const normalized = normalizeApiUrl(storedUrl);
        if (normalized === null) {
          return;
        }
        setApiUrl(normalized);
        setServerUrl(normalized);
      } catch {
        return;
      }
    };

    void hydrate().finally(() => {
      if (!cancelled) {
        setHydrated(true);
      }
    });

    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!hydrated || Platform.OS === "web") {
      return;
    }
    SplashScreen.hide();
  }, [hydrated]);

  const setContainerVisible = useCallback((id: number, visible: boolean) => {
    setExcludedContainerIds((current) => {
      const isExcluded = current.includes(id);
      if (visible) {
        return isExcluded ? current.filter((value) => value !== id) : current;
      }
      return isExcluded ? current : [...current, id];
    });
  }, []);

  const updateServerUrl = useCallback((rawUrl: string) => {
    const normalized = setApiUrl(rawUrl);
    if (normalized === null) {
      return null;
    }
    setServerUrl(normalized);
    void AsyncStorage.setItem(SERVER_URL_STORAGE_KEY, normalized).catch(() => undefined);
    return normalized;
  }, []);

  const setPrimaryColor = useCallback((color: ThemeColorId) => {
    setPrimaryColorState(color);
    void AsyncStorage.setItem(PRIMARY_COLOR_STORAGE_KEY, color).catch(() => undefined);
  }, []);

  const value = useMemo(
    () => ({
      shuffleShorts,
      setShuffleShorts,
      excludedContainerIds,
      setContainerVisible,
      serverUrl,
      updateServerUrl,
      primaryColor,
      setPrimaryColor,
    }),
    [
      shuffleShorts,
      excludedContainerIds,
      setContainerVisible,
      serverUrl,
      updateServerUrl,
      primaryColor,
      setPrimaryColor,
    ],
  );

  if (!hydrated) {
    return null;
  }

  return (
    <AppPreferencesContext.Provider value={value}>
      {children}
    </AppPreferencesContext.Provider>
  );
}

export function useAppPreferences(): AppPreferencesValue {
  const value = useContext(AppPreferencesContext);
  if (value === null) {
    throw new Error("useAppPreferences debe usarse dentro de AppPreferencesProvider");
  }
  return value;
}
