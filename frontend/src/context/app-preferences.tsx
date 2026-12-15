import { createContext, useContext, useState, type ReactNode } from "react";

interface AppPreferencesValue {
  shuffleShorts: boolean;
  setShuffleShorts: (value: boolean) => void;
  showNsfw: boolean;
  setShowNsfw: (value: boolean) => void;
}

const AppPreferencesContext = createContext<AppPreferencesValue | null>(null);

export function AppPreferencesProvider({ children }: { children: ReactNode }) {
  const [shuffleShorts, setShuffleShorts] = useState(false);
  const [showNsfw, setShowNsfw] = useState(false);

  return (
    <AppPreferencesContext.Provider
      value={{ shuffleShorts, setShuffleShorts, showNsfw, setShowNsfw }}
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
