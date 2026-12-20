import { useColorScheme } from "nativewind";
import { SURFACE } from "@/config/theme";

export function useTheme() {
  const { colorScheme } = useColorScheme();
  const isDark = colorScheme === "dark";
  return { isDark, ...SURFACE[isDark ? "dark" : "light"] };
}
