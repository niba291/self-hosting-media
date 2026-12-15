import { createContext, useContext, useState, type ReactNode } from "react";

interface AppPreferencesValue {
  shuffleShorts: boolean;
  setShuffleShorts: (value: boolean) => void;
  showNsfw: boolean;
  setShowNsfw: (value: boolean) => void;
  selectedMediaId: number | null;
  setSelectedMediaId: (value: number | null) => void;
}

const AppPreferencesContext = createContext<AppPreferencesValue | null>(null);

export function AppPreferencesProvider({ children }: { children: ReactNode }) {
  const [shuffleShorts, setShuffleShorts] = useState(false);
  const [showNsfw, setShowNsfw] = useState(false);
  const [selectedMediaId, setSelectedMediaId] = useState<number | null>(null);

  return (
    <AppPreferencesContext.Provider
      value={{ shuffleShorts, setShuffleShorts, showNsfw, setShowNsfw, selectedMediaId, setSelectedMediaId }}
    >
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
