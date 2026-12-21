import { useWindowDimensions } from "react-native";
import { useSidebarInset } from "@/context/sidebar-layout";

export function useContentWidth(): number {
  const { width } = useWindowDimensions();
  const inset = useSidebarInset();
  return Math.max(0, width - inset);
}
