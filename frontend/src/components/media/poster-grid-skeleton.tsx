import { useEffect, useRef } from "react";
import { Animated, Platform, View } from "react-native";

export interface PosterGridSkeletonProps {
  columns: number;
  cardWidth: number;
  rows?: number;
}

export function PosterGridSkeleton({ columns, cardWidth, rows = 3 }: PosterGridSkeletonProps) {
  const opacity = useRef(new Animated.Value(0.5)).current;

  useEffect(() => {
    const animation = Animated.loop(
      Animated.sequence([
        Animated.timing(opacity, {
          toValue: 1,
          duration: 700,
          useNativeDriver: Platform.OS !== "web",
        }),
        Animated.timing(opacity, {
          toValue: 0.5,
          duration: 700,
          useNativeDriver: Platform.OS !== "web",
        }),
      ]),
    );
    animation.start();
    return () => {
      animation.stop();
    };
  }, [opacity]);

  const placeholders = Array.from({ length: columns * rows }, (_, index) => index);

  return (
    <Animated.View className="flex-row flex-wrap gap-3" style={{ opacity }}>
      {placeholders.map((index) => (
        <View key={index} className="gap-1.5" style={{ width: cardWidth }}>
          <View className="rounded-xl bg-neutral-200 dark:bg-neutral-800" style={{ aspectRatio: 2 / 3 }} />
          <View className="h-3 w-3/4 rounded bg-neutral-200 dark:bg-neutral-800" />
        </View>
      ))}
    </Animated.View>
  );
}
