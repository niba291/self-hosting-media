import AsyncStorage from "@react-native-async-storage/async-storage";
import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { DEFAULT_API_URL, normalizeApiUrl, setApiUrl } from "@/config/env";

const SERVER_URL_STORAGE_KEY = "self-hosting-media.serverUrl";

interface AppPreferencesValue {
  shuffleShorts: boolean;
  setShuffleShorts: (value: boolean) => void;
  excludedContainerIds: number[];
  setContainerVisible: (id: number, visible: boolean) => void;
  serverUrl: string;
  updateServerUrl: (rawUrl: string) => string | null;
}

const AppPreferencesContext = createContext<AppPreferencesValue | null>(null);

export function AppPreferencesProvider({ children }: { children: ReactNode }) {
  const [shuffleShorts, setShuffleShorts] = useState(true);
  const [excludedContainerIds, setExcludedContainerIds] = useState<number[]>([]);
  const [serverUrl, setServerUrl] = useState(DEFAULT_API_URL);
  const [hydrated, setHydrated] = useState(false);

  useEffect(() => {
    let cancelled = false;
    setApiUrl(DEFAULT_API_URL);

    const hydrate = async () => {
      try {
        const stored = await AsyncStorage.getItem(SERVER_URL_STORAGE_KEY);
        if (cancelled || stored === null) {
          return;
        }
        const normalized = normalizeApiUrl(stored);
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

  const value = useMemo(
    () => ({
      shuffleShorts,
      setShuffleShorts,
      excludedContainerIds,
      setContainerVisible,
      serverUrl,
      updateServerUrl,
    }),
    [
      shuffleShorts,
      excludedContainerIds,
      setContainerVisible,
      serverUrl,
      updateServerUrl,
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
