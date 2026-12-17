import { createContext, useCallback, useContext, useMemo, useState, type ReactNode } from "react";

interface AppPreferencesValue {
  shuffleShorts: boolean;
  setShuffleShorts: (value: boolean) => void;
  excludedContainerIds: number[];
  setContainerVisible: (id: number, visible: boolean) => void;
}

const AppPreferencesContext = createContext<AppPreferencesValue | null>(null);

export function AppPreferencesProvider({ children }: { children: ReactNode }) {
  const [shuffleShorts, setShuffleShorts] = useState(true);
  const [excludedContainerIds, setExcludedContainerIds] = useState<number[]>([]);

  const setContainerVisible = useCallback((id: number, visible: boolean) => {
    setExcludedContainerIds((current) => {
      const isExcluded = current.includes(id);
      if (visible) {
        return isExcluded ? current.filter((value) => value !== id) : current;
      }
      return isExcluded ? current : [...current, id];
    });
  }, []);

  const value = useMemo(
    () => ({ shuffleShorts, setShuffleShorts, excludedContainerIds, setContainerVisible }),
    [shuffleShorts, excludedContainerIds, setContainerVisible],
  );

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
