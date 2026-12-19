import { Text, View } from "react-native";
import { Image } from "expo-image";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { MediaPlayer } from "@/components/player/media-player";
import { PlayerStatusScreen } from "@/components/player/player-status-screen";
import { SequenceNavButtons } from "@/components/player/sequence-nav-buttons";
import { TEXTS } from "@/config/texts";
import { useWatchStateEditor } from "@/hooks/use-watch-state";
import type { PlayerPageProps } from "@/interfaces";
import { absoluteMediaUrl } from "@/api";
import { formatYear } from "@/utils/format";
import { buildWatchState } from "@/utils/player";

export function PlayerPage(props: PlayerPageProps) {
  const { item, isActive, showPoster } = props;

  if (!isActive) {
    if (!showPoster) {
      return <View className="flex-1 bg-black" />;
    }
    const poster = absoluteMediaUrl(item.posterUrl) ?? absoluteMediaUrl(item.thumbnailUrl);
    return (
      <View className="flex-1 bg-black">
        {poster ? (
          <Image
            source={{ uri: poster }}
            style={{ width: "100%", height: "100%" }}
            contentFit="cover"
          />
        ) : null}
      </View>
    );
  }

  return <ActivePlayerPage {...props} />;
}

function ActivePlayerPage({
  item,
  isFocused,
  isLandscape,
  viewportWidth,
  viewportHeight,
  sequenceLength,
  onEnded,
  onPrev,
  onNext,
  onClose,
  onScrubChange,
  onRotate,
}: PlayerPageProps) {
  const { status, favorite, pendingAction, isPending, isError, handlePatch } = useWatchStateEditor(item);
  const watchState = buildWatchState(item, status, favorite);
  const metaParts = [item.year !== null ? formatYear(item.year) : null].filter(
    (value): value is string => value !== null,
  );

  if (!item.available) {
    return (
      <PlayerStatusScreen
        title={TEXTS.common.unavailable}
        description={`${item.title}. ${TEXTS.detail.unavailableDescription}`}
        onClose={onClose}
      />
    );
  }

  return (
    <View className="flex-1 bg-black">
      <MediaPlayer
        id={item.id}
        watchState={watchState}
        knownDurationSecs={item.durationSecs}
        title={item.title}
        autoPlay={isFocused}
        isLandscape={isLandscape}
        viewportWidth={viewportWidth}
        viewportHeight={viewportHeight}
        onRotate={onRotate}
        onClose={onClose}
        onEnded={onEnded}
        onScrubChange={onScrubChange}
        overlay={
          <View className="gap-2">
            {metaParts.length > 0 ? (
              <Text
                className="text-xs font-medium text-white/85"
                style={{
                  textShadowColor: "rgba(0,0,0,0.6)",
                  textShadowOffset: { width: 0, height: 1 },
                  textShadowRadius: 4,
                }}
              >
                {metaParts.join(" · ")}
              </Text>
            ) : null}
            <View className="flex-row items-center gap-4">
              <MediaActionButtons
                status={status}
                favorite={favorite}
                pendingAction={pendingAction}
                disabled={isPending}
                layout="horizontal"
                variant="overlay"
                onPatch={handlePatch}
              />
              {sequenceLength > 1 ? <SequenceNavButtons onPrev={onPrev} onNext={onNext} /> : null}
            </View>
            {isError ? (
              <Text className="text-xs font-medium text-red-300">{TEXTS.detail.saveError}</Text>
            ) : null}
          </View>
        }
      />
    </View>
  );
}
