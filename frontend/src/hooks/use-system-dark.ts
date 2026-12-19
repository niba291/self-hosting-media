import { useEffect, useState } from "react";
import { Appearance, Platform } from "react-native";

export function useSystemDark() {
  const [isDark, setIsDark] = useState(
    () => Platform.OS !== "web" && Appearance.getColorScheme() === "dark",
  );

  useEffect(() => {
    const apply = (scheme: string | null | undefined) => setIsDark(scheme === "dark");
    apply(Appearance.getColorScheme());
    const subscription = Appearance.addChangeListener(({ colorScheme }) => apply(colorScheme));
    return () => subscription.remove();
  }, []);

  return isDark;
}
