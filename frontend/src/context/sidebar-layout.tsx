import { createContext, useContext, type ReactNode } from "react";
import { Platform, useWindowDimensions } from "react-native";

export const SIDEBAR_WIDTH = 240;
export const SIDEBAR_COMPACT_WIDTH = 72;
export const SIDEBAR_COMPACT_BREAKPOINT = 768;

const SidebarInsetContext = createContext(0);

export function sidebarWidthFor(windowWidth: number): number {
  if (Platform.OS !== "web") {
    return 0;
  }
  return windowWidth < SIDEBAR_COMPACT_BREAKPOINT ? SIDEBAR_COMPACT_WIDTH : SIDEBAR_WIDTH;
}

export function SidebarLayoutProvider({ children }: { children: ReactNode }) {
  const { width } = useWindowDimensions();

  return (
    <SidebarInsetContext.Provider value={sidebarWidthFor(width)}>
      {children}
    </SidebarInsetContext.Provider>
  );
}

export function useSidebarInset(): number {
  return useContext(SidebarInsetContext);
}
