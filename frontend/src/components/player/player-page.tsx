import { Text, View } from "react-native";
import { Image } from "expo-image";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { ExpandableOverlayContent } from "@/components/player/expandable-overlay";
import { MediaPlayer } from "@/components/player/media-player";
import { PlayerUnavailableScreen } from "@/components/player/player-status-screens";
import { SequenceNavButtons } from "@/components/player/sequence-nav-buttons";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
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
  fullscreenContainerRef,
  sequenceLength,
  onEnded,
  onPrev,
  onNext,
  onClose,
  onScrubChange,
  onRotate,
}: PlayerPageProps) {
  const { textShadow } = useTheme();
  const { status, favorite, pendingAction, isPending, isError, handlePatch } = useWatchStateEditor(item);
  const watchState = buildWatchState(item, status, favorite);
  const metaParts = [item.year !== null ? formatYear(item.year) : null].filter(
    (value): value is string => value !== null,
  );
  const handleDoubleTap = () => {
    if (!favorite && !isPending) {
      handlePatch("favorite", { favorite: true });
    }
  };

  if (!item.available) {
    return <PlayerUnavailableScreen title={item.title} onClose={onClose} />;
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
        fullscreenContainerRef={fullscreenContainerRef}
        onRotate={onRotate}
        onClose={onClose}
        onEnded={onEnded}
        onScrubChange={onScrubChange}
        onDoubleTap={handleDoubleTap}
        overlay={
          <View pointerEvents="box-none" className="flex-row items-end gap-3">
            <View pointerEvents="box-none" className="flex-1 gap-1.5">
              {metaParts.length > 0 ? (
                <Text pointerEvents="none" className="text-xs font-medium text-white/85" style={textShadow}>
                  {metaParts.join(" · ")}
                </Text>
              ) : null}
              <ExpandableOverlayContent
                tags={item.tags}
                description={item.description}
                textClassName="text-xs leading-4 text-white/85"
                textStyle={textShadow}
                onDoubleTap={handleDoubleTap}
              />
              {isError ? (
                <Text pointerEvents="none" className="text-xs font-medium text-red-300">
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
                onPatch={handlePatch}
              />
              {sequenceLength > 1 ? <SequenceNavButtons onPrev={onPrev} onNext={onNext} /> : null}
            </View>
          </View>
        }
      />
    </View>
  );
}
