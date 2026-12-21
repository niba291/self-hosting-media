import { createContext, useContext, type ReactNode } from "react";
import { Platform } from "react-native";

export const SIDEBAR_WIDTH = 72;

const SidebarInsetContext = createContext(0);

export function sidebarInsetFor(platform: string): number {
  return platform === "web" ? SIDEBAR_WIDTH : 0;
}

export function SidebarLayoutProvider({ children }: { children: ReactNode }) {
  return (
    <SidebarInsetContext.Provider value={sidebarInsetFor(Platform.OS)}>
      {children}
    </SidebarInsetContext.Provider>
  );
}

export function useSidebarInset(): number {
  return useContext(SidebarInsetContext);
}
