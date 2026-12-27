import { Text, View } from "react-native";
import { MediaProgressBar, PlayerBottomScrim } from "@/components/player/player-controls";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { PlayerBottomBarProps } from "@/interfaces";
import { formatClock } from "@/utils/format";

export function PlayerBottomBar({
  overlay,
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
  const { accent, textShadow } = useTheme();

  return (
    <>
      <PlayerBottomScrim height={scrimHeight} />
      <View
        pointerEvents="box-none"
        className="absolute bottom-0 left-0 right-0"
        style={{ paddingBottom, paddingLeft, paddingRight }}
      >
        {overlay ? (
          <View pointerEvents="box-none" className="mb-4">
            {overlay}
          </View>
        ) : null}
        <View onTouchStart={() => onShowControls()}>
          <MediaProgressBar
            progressPct={progressPct}
            color={accent}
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
        </View>
        <View pointerEvents="none" className="mt-0.5 flex-row items-center">
          <Text className="text-xs font-medium text-white" style={textShadow}>
            {formatClock(currentTime, "0:00")} / {formatClock(durationSecs, "0:00")}
          </Text>
        </View>
      </View>
    </>
  );
}
