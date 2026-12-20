import { Text, View } from "react-native";
import { MediaProgressBar, PlayerBottomScrim } from "@/components/player/player-controls";
import { COLORS, TEXT_SHADOW } from "@/config/theme";
import { TEXTS } from "@/config/texts";
import type { PlayerBottomBarProps } from "@/interfaces";
import { formatClock } from "@/utils/format";

export function PlayerBottomBar({
  overlay,
  width,
  scrimHeight,
  paddingBottom,
  paddingLeft,
  paddingRight,
  progressPct,
  currentTime,
  durationSecs,
  accessibilityLabel,
  onShowControls,
  onScrubStart,
  onScrubMove,
  onScrubEnd,
  onSeekBy,
}: PlayerBottomBarProps) {
  return (
    <>
      <PlayerBottomScrim width={width} height={scrimHeight} />
      <View
        onTouchStart={() => onShowControls()}
        className="absolute bottom-0 left-0 right-0"
        style={{ paddingBottom, paddingLeft, paddingRight }}
      >
        {overlay ? (
          <View onTouchStart={() => onShowControls()} className="mb-4">
            {overlay}
          </View>
        ) : null}
        <MediaProgressBar
          progressPct={progressPct}
          color={COLORS.accent}
          accessibilityLabel={accessibilityLabel}
          accessibilityText={TEXTS.common.timeOfTotal(
            formatClock(currentTime, "0:00"),
            formatClock(durationSecs, "0:00"),
          )}
          onScrubStart={onScrubStart}
          onScrubMove={onScrubMove}
          onScrubEnd={onScrubEnd}
          onSeekBy={onSeekBy}
        />
        <View className="mt-0.5 flex-row items-center">
          <Text className="text-xs font-medium text-white" style={TEXT_SHADOW}>
            {formatClock(currentTime, "0:00")} / {formatClock(durationSecs, "0:00")}
          </Text>
        </View>
      </View>
    </>
  );
}
