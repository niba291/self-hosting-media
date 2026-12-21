import { useSyncExternalStore } from "react";

const listeners = new Set<() => void>();
let observer: MutationObserver | null = null;

function subscribe(callback: () => void) {
  if (typeof document === "undefined") {
    return () => undefined;
  }
  listeners.add(callback);
  if (!observer) {
    observer = new MutationObserver(() => {
      for (const listener of listeners) {
        listener();
      }
    });
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["class", "style"],
    });
  }
  return () => {
    listeners.delete(callback);
    if (listeners.size === 0) {
      observer?.disconnect();
      observer = null;
    }
  };
}

function getSnapshot(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

export function useColorVariable(name: string): string {
  return useSyncExternalStore(
    subscribe,
    () => getSnapshot(name),
    () => "",
  );
}
