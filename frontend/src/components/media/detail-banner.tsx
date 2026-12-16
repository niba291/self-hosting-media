import { useId } from "react";
import { useWindowDimensions, View } from "react-native";
import { ArtworkImage, FadeGradient } from "@/components/media/artwork";

export interface DetailBannerProps {
  bannerUri: string | null;
  fallbackUri: string | null;
  title: string;
  fadeColor: string;
}

export function DetailBanner({ bannerUri, fallbackUri, title, fadeColor }: DetailBannerProps) {
  const { height } = useWindowDimensions();
  const gradientId = `detailfade-${useId().replace(/:/g, "")}`;
  const heroHeight = Math.round(height * 0.42);

  return (
    <View style={{ height: heroHeight }} className="w-full overflow-hidden bg-neutral-200 dark:bg-neutral-800">
      <ArtworkImage
        uri={bannerUri}
        fallbackUri={fallbackUri}
        title={title}
        fallbackClassName="text-4xl font-bold text-neutral-500 dark:text-neutral-400"
      />
      <FadeGradient id={gradientId} preset="banner" start="0.45" opacity={1} color={fadeColor} />
    </View>
  );
}
