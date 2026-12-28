import { memo, useCallback } from "react";
import { Text, View } from "react-native";
import { ShortPlayer } from "@/components/player/short-player";
import { ShortPosterBackground } from "@/components/player/short-poster";
import { OverlayBadge } from "@/components/ui/overlay-badge";
import { UnavailableOverlay } from "@/components/ui/unavailable-overlay";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { ShortItemProps } from "@/interfaces";
import { buildShortBadges } from "@/utils/shorts";

export const ShortItem = memo(function ShortItem({
  item,
  index,
  height,
  isActive,
  isFocused,
  onEnded,
  onScrubChange,
  onPrev,
  onNext,
  canGoPrev,
  canGoNext,
  sequenceLength,
}: ShortItemProps) {
  const { shortTextShadow } = useTheme();
  const showPlayer = isActive && item.available;
  const badges = buildShortBadges(item, item.watchStatus);
  const handleEnded = useCallback(
    () => onEnded?.(index) ?? false,
    [onEnded, index],
  );

  return (
    <View style={{ height }} className="relative overflow-hidden bg-black">
      {showPlayer ? (
        <ShortPlayer
          item={item}
          isActive={isActive}
          isFocused={isFocused}
          onEnded={onEnded ? handleEnded : undefined}
          onScrubChange={onScrubChange}
          onPrev={onPrev}
          onNext={onNext}
          canGoPrev={canGoPrev}
          canGoNext={canGoNext}
          sequenceLength={sequenceLength}
        />
      ) : (
        <>
          <ShortPosterBackground item={item} />
          <View pointerEvents="none" className="absolute bottom-0 left-0 right-0 px-4 pb-7">
            <Text numberOfLines={2} className="text-lg font-bold text-white" style={shortTextShadow}>
              {item.title}
            </Text>
            {item.description ? (
              <Text numberOfLines={2} className="mt-1 text-xs leading-4 text-white/85" style={shortTextShadow}>
                {item.description}
              </Text>
            ) : null}
            <View className="mt-2 flex-row flex-wrap gap-1.5">
              {badges.map((badge) => (
                <OverlayBadge key={badge} label={badge} shape="pill" size="md" />
              ))}
            </View>
          </View>
        </>
      )}
      {!item.available ? (
        <UnavailableOverlay label={TEXTS.common.unavailable} dim={false} size="md" />
      ) : null}
    </View>
  );
});
