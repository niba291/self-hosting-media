import { Image } from "expo-image";
import { useState } from "react";
import { Platform, Text, View, type StyleProp, type ViewStyle } from "react-native";
import Svg, { Defs, LinearGradient, Rect, Stop } from "react-native-svg";
import { initialOf } from "@/utils/media";

export interface ArtworkImageProps {
  uri: string | null;
  fallbackUri?: string | null;
  title: string;
  available?: boolean;
  blurred?: boolean;
  fallback?: string;
  fallbackClassName?: string;
  contentFit?: "cover" | "contain";
  recyclingKey?: string;
  transition?: number;
  showFallback?: boolean;
  className?: string;
  style?: StyleProp<ViewStyle>;
}

export function ArtworkImage({
  uri,
  fallbackUri,
  title,
  available = true,
  blurred = false,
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
          blurRadius={blurred ? 20 : 0}
          onError={handleError}
          accessibilityLabel={title}
        />
      ) : showFallback ? (
        <View className="h-full w-full items-center justify-center">
          <Text className={fallbackClassName}>{fallback ?? initialOf(title)}</Text>
        </View>
      ) : null}
    </View>
  );
}

export type FadePreset = "poster" | "banner" | "row";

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

export interface FadeGradientProps {
  id: string;
  preset?: FadePreset;
  start?: string;
  opacity?: number;
  color?: string;
}

export function FadeGradient({ id, preset = "poster", start, opacity, color = "#000000" }: FadeGradientProps) {
  const presetValues = PRESETS[preset];

  return (
    <Svg
      width="100%"
      height="100%"
      style={{ position: "absolute", top: 0, left: 0, right: 0, bottom: 0 }}
      pointerEvents="none"
    >
      <Defs>
        <LinearGradient id={id} x1="0" y1="0" x2="0" y2="1">
          <Stop offset={start ?? presetValues.start} stopColor={color} stopOpacity="0" />
          <Stop offset="1" stopColor={color} stopOpacity={opacity ?? presetValues.opacity} />
        </LinearGradient>
      </Defs>
      <Rect x="0" y="0" width="100%" height="100%" fill={`url(#${id})`} />
    </Svg>
  );
}
