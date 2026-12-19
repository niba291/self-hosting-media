import { useState } from "react";
import { Pressable, Text, View } from "react-native";
import { Image } from "expo-image";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { MediaPlayer } from "@/components/player/media-player";
import { PlayerStatusScreen } from "@/components/player/player-status-screen";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { usePatchWatchState } from "@/hooks/use-watch-state";
import type { MediaSummary, WatchStatePatch, WatchStatus } from "@/api";
import { absoluteMediaUrl } from "@/api";
import { formatYear } from "@/utils/format";
import { buildWatchState } from "@/utils/player";

export interface PlayerPageProps {
  item: MediaSummary;
  isActive: boolean;
  showPoster: boolean;
  isFocused: boolean;
  isLandscape: boolean;
  viewportWidth: number;
  viewportHeight: number;
  sequenceLength: number;
  onEnded: () => boolean;
  onPrev: () => void;
  onNext: () => void;
  onClose: () => void;
  onScrubChange: (scrubbing: boolean) => void;
  onRotate: () => void;
}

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
  const patchMutation = usePatchWatchState(item.id);
  const [pendingAction, setPendingAction] = useState<string | null>(null);
  const [statusOverride, setStatusOverride] = useState<{ watchStatus: WatchStatus; value: WatchStatus } | null>(
    null,
  );
  const [favoriteOverride, setFavoriteOverride] = useState<{ favorite: boolean; value: boolean } | null>(null);
  const status =
    statusOverride && statusOverride.watchStatus === item.watchStatus
      ? statusOverride.value
      : item.watchStatus;
  const baseFavorite = Boolean(item.favorite);
  const favorite =
    favoriteOverride && favoriteOverride.favorite === baseFavorite ? favoriteOverride.value : baseFavorite;

  const watchState = buildWatchState(item, status, favorite);

  const handlePatch = (action: string, body: WatchStatePatch) => {
    setPendingAction(action);
    if (body.status !== undefined) {
      setStatusOverride({ watchStatus: item.watchStatus, value: body.status });
    }
    if (body.favorite !== undefined) {
      setFavoriteOverride({ favorite: baseFavorite, value: body.favorite });
    }
    patchMutation.mutate(body, {
      onError: () => {
        setStatusOverride(null);
        setFavoriteOverride(null);
      },
      onSettled: () => setPendingAction(null),
    });
  };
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
                disabled={patchMutation.isPending}
                layout="horizontal"
                variant="overlay"
                onPatch={handlePatch}
              />
              {sequenceLength > 1 ? (
                <View className="flex-row items-center gap-2">
                  <Pressable
                    accessibilityRole="button"
                    accessibilityLabel={TEXTS.player.previousVideo}
                    onPress={onPrev}
                    className="h-10 w-10 items-center justify-center rounded-full"
                  >
                    <Icon name="chevron-left" size={22} color="#ffffff" />
                  </Pressable>
                  <Pressable
                    accessibilityRole="button"
                    accessibilityLabel={TEXTS.player.nextVideo}
                    onPress={onNext}
                    className="h-10 w-10 items-center justify-center rounded-full"
                  >
                    <Icon name="chevron-right" size={22} color="#ffffff" />
                  </Pressable>
                </View>
              ) : null}
            </View>
            {patchMutation.isError ? (
              <Text className="text-xs font-medium text-red-300">{TEXTS.detail.saveError}</Text>
            ) : null}
          </View>
        }
      />
    </View>
  );
}
