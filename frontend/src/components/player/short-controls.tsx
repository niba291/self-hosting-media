import { Text, View } from "react-native";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import {
  MediaProgressBar,
  PlayerBottomScrim,
  PlayerCenterButton,
} from "@/components/player/player-controls";
import { SequenceNavButtons } from "@/components/player/sequence-nav-buttons";
import { OverlayBadge } from "@/components/ui/overlay-badge";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { ShortControlsProps } from "@/interfaces";
import { formatClock } from "@/utils/format";

export function ShortControls({
  item,
  badges,
  isPlaying,
  status,
  favorite,
  pendingAction,
  isPending,
  isError,
  progressPct,
  positionSecs,
  durationSecs,
  scrimHeight,
  sequenceLength,
  canGoPrev,
  canGoNext,
  onTogglePlayback,
  onPatch,
  onPrev,
  onNext,
  onShowControls,
  onScrubStart,
  onScrubMove,
  onScrubEnd,
  onSeekBy,
}: ShortControlsProps) {
  const { accent, shortTextShadow } = useTheme();

  return (
    <View pointerEvents="box-none" className="absolute bottom-0 left-0 right-0 top-0">
      <PlayerCenterButton
        isPlaying={isPlaying}
        accessibilityLabel={isPlaying ? TEXTS.shorts.pause : TEXTS.shorts.play}
        onPress={onTogglePlayback}
      />
      <PlayerBottomScrim height={scrimHeight} />
      <View
        pointerEvents="box-none"
        className="absolute bottom-0 left-0 right-0 px-4"
        style={{ paddingBottom: 6 }}
      >
        <View pointerEvents="box-none" className="flex-row items-end gap-3">
          <View pointerEvents="none" className="flex-1">
            <Text numberOfLines={2} className="text-base font-bold text-white" style={shortTextShadow}>
              {item.title}
            </Text>
            {item.description ? (
              <Text numberOfLines={2} className="mt-1 text-xs leading-4 text-white/85" style={shortTextShadow}>
                {item.description}
              </Text>
            ) : null}
            <View className="mt-1.5 flex-row flex-wrap gap-1.5">
              {badges.map((badge) => (
                <OverlayBadge key={badge} label={badge} shape="pill" size="md" />
              ))}
            </View>
            {isError ? (
              <Text className="mt-1 text-xs font-medium text-red-300">{TEXTS.detail.saveError}</Text>
            ) : null}
          </View>
          <View pointerEvents="box-none" className="items-center gap-2">
            <MediaActionButtons
              status={status}
              favorite={favorite}
              links={item.links}
              pendingAction={pendingAction}
              disabled={isPending}
              variant="overlay"
              onPatch={onPatch}
            />
            {(sequenceLength ?? 1) > 1 ? (
              <SequenceNavButtons
                canGoPrev={canGoPrev}
                canGoNext={canGoNext}
                onPrev={onPrev}
                onNext={onNext}
              />
            ) : null}
          </View>
        </View>
        <View className="mt-1" onTouchStart={() => onShowControls()}>
          <MediaProgressBar
            progressPct={progressPct}
            color={accent}
            accessibilityLabel={TEXTS.shorts.seekBarA11y}
            accessibilityText={TEXTS.common.timeOfTotal(
              formatClock(positionSecs, "—"),
              formatClock(durationSecs, "—"),
            )}
            onScrubStart={onScrubStart}
            onScrubMove={onScrubMove}
            onScrubEnd={onScrubEnd}
            onSeekBy={onSeekBy}
          />
        </View>
        <View pointerEvents="none" className="flex-row items-center">
          <Text className="text-xs font-medium text-white" style={shortTextShadow}>
            {formatClock(positionSecs, "—")} / {formatClock(durationSecs, "—")}
          </Text>
        </View>
      </View>
    </View>
  );
}
