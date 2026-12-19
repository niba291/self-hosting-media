import { useCallback, useEffect, useState } from "react";
import * as ScreenOrientation from "expo-screen-orientation";
import { Platform, useWindowDimensions, type LayoutChangeEvent } from "react-native";
import type { UsePlayerViewportResult } from "@/interfaces";

export function usePlayerViewport(): UsePlayerViewportResult {
  const { width: windowWidth, height: windowHeight } = useWindowDimensions();
  const [viewport, setViewport] = useState({ width: windowWidth, height: windowHeight });
  const viewportWidth = viewport.width;
  const viewportHeight = viewport.height;
  const isLandscape = viewportWidth > viewportHeight;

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

  const handleLayout = useCallback((event: LayoutChangeEvent) => {
    const { width, height } = event.nativeEvent.layout;
    if (width <= 0 || height <= 0) {
      return;
    }
    setViewport((prev) =>
      Math.abs(prev.width - width) <= 1 && Math.abs(prev.height - height) <= 1
        ? prev
        : { width, height },
    );
  }, []);

  return { viewportWidth, viewportHeight, isLandscape, handleLayout, handleManualRotate };
}
