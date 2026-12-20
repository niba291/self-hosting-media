import { ArtworkImage } from "@/components/media/artwork";
import { Icon } from "@/components/ui/icon";
import { useTheme } from "@/hooks/use-theme";
import { absoluteMediaUrl, mediaThumbnailUrl } from "@/api";
import type { ShortPosterBackgroundProps } from "@/interfaces";

export function ShortPosterBackground({ item }: ShortPosterBackgroundProps) {
  const { mutedIcon } = useTheme();

  return (
    <ArtworkImage
      uri={absoluteMediaUrl(item.posterUrl)}
      fallbackUri={mediaThumbnailUrl(item.id)}
      title={item.title}
      available={item.available}
      contentFit="contain"
      recyclingKey={String(item.id)}
      transition={0}
      className="absolute bottom-0 left-0 right-0 top-0 bg-neutral-900"
      fallback={<Icon name="play" size={40} color={mutedIcon} />}
    />
  );
}
