import { Image } from "expo-image";
import { LinearGradient } from "expo-linear-gradient";
import { useState } from "react";
import { Platform, Text, View } from "react-native";
import { useTheme } from "@/hooks/use-theme";
import type { ArtworkImageProps, FadeGradientProps, FadePreset } from "@/interfaces";
import { initialOf } from "@/utils/media";

export function ArtworkImage({
  uri,
  fallbackUri,
  title,
  available = true,
  fallback,
  fallbackClassName = "text-3xl font-bold text-neutral-500 dark:text-neutral-400",
  contentFit = "cover",
  recyclingKey,
  transition = 200,
  showFallback = true,
  className = "h-full w-full",
  style,
}: ArtworkImageProps) {
  const [primaryFailed, setPrimaryFailed] = useState(false);
  const [fallbackFailed, setFallbackFailed] = useState(false);
  const activeUri = primaryFailed ? fallbackUri : uri;
  const showImage = available && activeUri !== null && !fallbackFailed;

  const handleError = () => {
    if (!primaryFailed && fallbackUri && fallbackUri !== uri) {
      setPrimaryFailed(true);
      return;
    }
    setFallbackFailed(true);
  };

  return (
    <View className={className} style={style}>
      {showImage ? (
        <Image
          source={{ uri: activeUri }}
          style={{ width: "100%", height: "100%" }}
          contentFit={contentFit}
          transition={transition}
          recyclingKey={recyclingKey ?? activeUri}
          onError={handleError}
          accessibilityLabel={title}
        />
      ) : showFallback ? (
        <View className="h-full w-full items-center justify-center">
          {fallback === undefined || typeof fallback === "string" ? (
            <Text className={fallbackClassName}>{fallback ?? initialOf(title)}</Text>
          ) : (
            fallback
          )}
        </View>
      ) : null}
    </View>
  );
}

const PRESETS: Record<FadePreset, { start: string; opacity: number }> = {
  poster: {
    start: Platform.OS === "web" ? "0.7" : "0.55",
    opacity: Platform.OS === "web" ? 0.45 : 0.85,
  },
  banner: {
    start: Platform.OS === "web" ? "0.55" : "0",
    opacity: Platform.OS === "web" ? 0.45 : 0.85,
  },
  row: {
    start: Platform.OS === "web" ? "0.7" : "0.55",
    opacity: Platform.OS === "web" ? 0.45 : 0.85,
  },
};

function parseChannels(color: string): [number, number, number] | null {
  const hex = color.trim();
  if (!hex.startsWith("#")) {
    return null;
  }
  let r: number;
  let g: number;
  let b: number;
  if (hex.length === 4) {
    r = parseInt(hex[1] + hex[1], 16);
    g = parseInt(hex[2] + hex[2], 16);
    b = parseInt(hex[3] + hex[3], 16);
  } else if (hex.length === 7) {
    r = parseInt(hex.slice(1, 3), 16);
    g = parseInt(hex.slice(3, 5), 16);
    b = parseInt(hex.slice(5, 7), 16);
  } else {
    return null;
  }
  if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) {
    return null;
  }
  return [r, g, b];
}

function withAlpha(color: string, alpha: number, fallback: string): string {
  const channels = parseChannels(color) ?? parseChannels(fallback);
  if (!channels) {
    return fallback;
  }
  const [r, g, b] = channels;
  return `rgba(${r}, ${g}, ${b}, ${Math.min(1, Math.max(0, alpha))})`;
}

export function FadeGradient({
  preset = "poster",
  start,
  opacity,
  color,
  direction = "down",
  width,
  height,
}: FadeGradientProps) {
  const { black } = useTheme();
  const baseColor = color ?? black;
  const presetValues = PRESETS[preset];
  const startOffset = Math.min(0.999, Math.max(0, Number(start ?? presetValues.start) || 0));
  const endOpacity = opacity ?? presetValues.opacity;
  const colors = [
    withAlpha(baseColor, 0, black),
    withAlpha(baseColor, endOpacity, black),
  ] as const;
  const locations = [startOffset, 1] as const;
  const startPoint = direction === "up" ? { x: 0.5, y: 1 } : { x: 0.5, y: 0 };
  const endPoint = direction === "up" ? { x: 0.5, y: 0 } : { x: 0.5, y: 1 };
  const sizeStyle =
    width !== undefined && height !== undefined
      ? { width, height }
      : { left: 0, right: 0, top: 0, bottom: 0 };

  return (
    <LinearGradient
      colors={colors}
      locations={locations}
      start={startPoint}
      end={endPoint}
      dither={false}
      style={[{ position: "absolute", top: 0, left: 0 }, sizeStyle]}
      pointerEvents="none"
    />
  );
}
