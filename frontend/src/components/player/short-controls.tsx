import { Text, View } from "react-native";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { ExpandableOverlayContent } from "@/components/player/expandable-overlay";
import {
  MediaProgressBar,
  PlayerBottomScrim,
  PlayerCenterButton,
} from "@/components/player/player-controls";
import { SequenceNavButtons } from "@/components/player/sequence-nav-buttons";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { ShortControlsProps } from "@/interfaces";
import { formatClock } from "@/utils/format";
import { buildShortBadges } from "@/utils/shorts";

export function ShortControls({
  item,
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
  onDoubleTap,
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
          <View pointerEvents="box-none" className="flex-1">
            <Text
              pointerEvents="none"
              numberOfLines={2}
              className="text-base font-bold text-white"
              style={shortTextShadow}
            >
              {item.title}
            </Text>
            <ExpandableOverlayContent
              tags={buildShortBadges(item, status)}
              description={item.description}
              badgeShape="pill"
              badgeSize="md"
              className="mt-1.5"
              textClassName="text-xs leading-4 text-white/85"
              textStyle={shortTextShadow}
              onDoubleTap={onDoubleTap}
            />
            {isError ? (
              <Text pointerEvents="none" className="mt-1 text-xs font-medium text-red-300">
                {TEXTS.detail.saveError}
              </Text>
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
