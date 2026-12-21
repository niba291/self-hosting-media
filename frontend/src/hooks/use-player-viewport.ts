import { useCallback, useEffect } from "react";
import * as ScreenOrientation from "expo-screen-orientation";
import { Platform, useWindowDimensions } from "react-native";
import type { UsePlayerViewportResult } from "@/interfaces";

export function usePlayerViewport(): UsePlayerViewportResult {
  const { width, height } = useWindowDimensions();
  const isLandscape = width > height;

  useEffect(() => {
    return () => {
      if (Platform.OS === "web") {
        return;
      }
      void ScreenOrientation.lockAsync(ScreenOrientation.OrientationLock.PORTRAIT_UP).catch(
        () => undefined,
      );
    };
  }, []);

  const handleManualRotate = useCallback(() => {
    if (Platform.OS === "web") {
      return;
    }
    void ScreenOrientation.lockAsync(
      !isLandscape
        ? ScreenOrientation.OrientationLock.LANDSCAPE
        : ScreenOrientation.OrientationLock.PORTRAIT_UP,
    ).catch(() => undefined);
  }, [isLandscape]);

  return { isLandscape, handleManualRotate };
}
