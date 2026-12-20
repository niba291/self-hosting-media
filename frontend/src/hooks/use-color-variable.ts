import { useUnstableNativeVariable } from "nativewind";

export function useColorVariable(name: string): string {
  const value = useUnstableNativeVariable(name);
  return typeof value === "string" ? value : "";
}
