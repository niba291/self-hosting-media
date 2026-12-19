import { useEvent, useEventListener } from "expo";
import { Image } from "expo-image";
import { VideoView, useVideoPlayer } from "expo-video";
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Pressable,
  Text,
  useWindowDimensions,
  View,
  type GestureResponderEvent,
} from "react-native";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import {
  MediaProgressBar,
  PlayerBottomScrim,
  PlayerCenterButton,
  SeekFeedback,
  SEEK_SECONDS,
} from "@/components/player/player-controls";
import { SequenceNavButtons } from "@/components/player/sequence-nav-buttons";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import {
  useControlsVisibility,
  useScrubChange,
  useSeekFeedback,
  useTapControls,
} from "@/hooks/use-player-controls";
import { useWatchProgressReporter, useWatchStateEditor } from "@/hooks/use-watch-state";
import { absoluteMediaUrl, mediaStreamUrl, mediaThumbnailUrl } from "@/api";
import type { MediaSummary, SeekSide, ShortItemProps, ShortPlayerProps, WatchStatus } from "@/interfaces";
import { formatClock } from "@/utils/format";

function buildBadges(item: MediaSummary, status: WatchStatus): string[] {
  const badges: string[] = [TEXTS.shorts.title];
  if (status !== "none") {
    badges.push(TEXTS.watchStatus[status]);
  }
  if (item.progressPct > 0) {
    badges.push(TEXTS.common.percentSeen(item.progressPct));
  }
  for (const tag of item.tags.slice(0, 2)) {
    badges.push(tag);
  }
  return badges;
}

const TEXT_SHADOW = {
  textShadowColor: "rgba(0, 0, 0, 0.65)",
  textShadowOffset: { width: 0, height: 1 },
  textShadowRadius: 4,
};

function PosterBackground({ item }: { item: MediaSummary }) {
  const [failedId, setFailedId] = useState<number | null>(null);

  if (!item.available || failedId === item.id) {
    return (
      <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center bg-neutral-900">
        <Icon name="play" size={40} color="#737373" />
      </View>
    );
  }

  return (
    <View className="absolute bottom-0 left-0 right-0 top-0 bg-neutral-900">
      <Image
        source={{ uri: absoluteMediaUrl(item.posterUrl) ?? mediaThumbnailUrl(item.id) }}
        style={{ width: "100%", height: "100%" }}
        contentFit="contain"
        recyclingKey={String(item.id)}
        onError={() => setFailedId(item.id)}
        accessibilityLabel={item.title}
      />
    </View>
  );
}

function ShortPlayer({
  item,
  isActive,
  isFocused,
  onEnded,
  onScrubChange,
  onPrev,
  onNext,
  canGoPrev,
  canGoNext,
  sequenceLength,
}: ShortPlayerProps) {
  const shouldPlay = isActive && isFocused;
  const { height: windowHeight, width: windowWidth } = useWindowDimensions();
  const bottomScrimHeight = Math.min(420, Math.max(220, windowHeight * 0.5));
  const [holdPaused, setHoldPaused] = useState(false);
  const [hasFirstFrame, setHasFirstFrame] = useState(false);
  const [progressPct, setProgressPct] = useState(0);
  const [positionSecs, setPositionSecs] = useState(0);
  const [durationSecs, setDurationSecs] = useState(item.durationSecs ?? 0);
  const [isPlaying, setIsPlaying] = useState(false);
  const positionRef = useRef(0);
  const durationRef = useRef(item.durationSecs ?? 0);
  const endedRef = useRef(false);
  const holdTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const manuallyPausedRef = useRef(false);
  const holdTriggeredRef = useRef(false);
  const onEndedRef = useRef(onEnded);
  const source = useMemo(() => ({ uri: mediaStreamUrl(item.id) }), [item.id]);

  const player = useVideoPlayer(source, (instance) => {
    instance.loop = false;
    instance.muted = false;
    instance.bufferOptions = {
      preferredForwardBufferDuration: 6,
      minBufferForPlayback: 2,
      waitsToMinimizeStalling: true,
    };
    instance.timeUpdateEventInterval = 1;
    instance.currentTime = 0;
  });

  const { status: playerStatus } = useEvent(player, "statusChange", { status: player.status });
  const { status, favorite, pendingAction, isPending, isError, handlePatch } = useWatchStateEditor(item);
  const { report, reset: resetReportedProgress } = useWatchProgressReporter(item.id, {
    minDeltaSecs: 0.05,
    requirePositivePosition: true,
  });
  const { isScrubbingRef, setScrubbing } = useScrubChange(onScrubChange);
  const { seekFeedback, flashSeek } = useSeekFeedback();
  const {
    controlsVisible,
    setControlsVisible,
    clearControlsTimer,
    scheduleHideControls,
    showControls,
    toggleControls,
  } = useControlsVisibility(isPlaying);

  useEffect(() => {
    onEndedRef.current = onEnded;
  });

  const reportProgress = useCallback(() => {
    report(positionRef.current, durationRef.current);
  }, [report]);

  useEventListener(player, "playingChange", ({ isPlaying: playing }) => {
    setIsPlaying(playing);
    if (playing) {
      setControlsVisible(true);
      scheduleHideControls();
      return;
    }
    clearControlsTimer();
    setControlsVisible(true);
  });

  useEventListener(player, "timeUpdate", ({ currentTime }) => {
    if (isScrubbingRef.current) {
      return;
    }
    positionRef.current = currentTime;
    const duration = player.duration > 0 ? player.duration : durationRef.current;
    if (duration > 0) {
      durationRef.current = duration;
    }
    setPositionSecs(currentTime);
    setDurationSecs(duration > 0 ? duration : durationRef.current);
    setProgressPct(duration > 0 ? Math.min(100, Math.max(0, (currentTime / duration) * 100)) : 0);
  });

  useEventListener(player, "playToEnd", () => {
    reportProgress();
    endedRef.current = true;
    const advanced = onEndedRef.current?.() ?? false;
    if (!advanced) {
      endedRef.current = false;
      player.currentTime = 0;
      positionRef.current = 0;
      resetReportedProgress();
      setProgressPct(0);
      setPositionSecs(0);
      player.play();
    }
  });

  useEffect(() => {
    if (!shouldPlay) {
      manuallyPausedRef.current = false;
    }
    if (shouldPlay && !holdPaused && !manuallyPausedRef.current) {
      if (endedRef.current) {
        endedRef.current = false;
        player.currentTime = 0;
        positionRef.current = 0;
        setProgressPct(0);
        setPositionSecs(0);
      }
      player.play();
      return;
    }
    if (player.playing) {
      player.pause();
    }
    setScrubbing(false);
    if (Number.isFinite(player.currentTime)) {
      positionRef.current = player.currentTime;
    }
    if (player.duration > 0) {
      durationRef.current = player.duration;
    }
    reportProgress();
  }, [player, reportProgress, setScrubbing, shouldPlay, holdPaused]);

  useEffect(() => {
    return () => {
      reportProgress();
    };
  }, [reportProgress]);

  useEffect(() => {
    return () => {
      if (holdTimerRef.current !== null) {
        clearTimeout(holdTimerRef.current);
      }
    };
  }, []);

  const handleSeekBy = useCallback(
    (deltaSecs: number) => {
      const duration = player.duration > 0 ? player.duration : durationRef.current;
      if (!(duration > 0)) {
        return;
      }
      const next = Math.min(Math.max(player.currentTime + deltaSecs, 0), duration);
      player.currentTime = next;
      endedRef.current = false;
      positionRef.current = next;
      setPositionSecs(next);
      setProgressPct((next / duration) * 100);
    },
    [player],
  );

  const seekToFraction = useCallback(
    (fraction: number) => {
      const duration = player.duration > 0 ? player.duration : durationRef.current;
      if (!(duration > 0)) {
        return;
      }
      const next = Math.min(Math.max(fraction, 0), 1) * duration;
      player.currentTime = next;
      endedRef.current = false;
      positionRef.current = next;
      setPositionSecs(next);
      setProgressPct((next / duration) * 100);
      clearControlsTimer();
    },
    [player, clearControlsTimer],
  );

  const handleScrubStart = useCallback(
    (fraction: number) => {
      setScrubbing(true);
      seekToFraction(fraction);
    },
    [seekToFraction, setScrubbing],
  );

  const handleScrubMove = useCallback(
    (fraction: number) => {
      seekToFraction(fraction);
    },
    [seekToFraction],
  );

  const handleScrubEnd = useCallback(() => {
    if (!isScrubbingRef.current) {
      return;
    }
    setScrubbing(false);
    showControls();
  }, [isScrubbingRef, setScrubbing, showControls]);

  const togglePlayback = useCallback(() => {
    if (!shouldPlay) {
      return;
    }
    if (isPlaying) {
      manuallyPausedRef.current = true;
      player.pause();
    } else {
      manuallyPausedRef.current = false;
      endedRef.current = false;
      player.play();
    }
    showControls();
  }, [shouldPlay, isPlaying, player, showControls]);

  const handleSeek = useCallback(
    (side: SeekSide) => {
      handleSeekBy(side === "left" ? -SEEK_SECONDS : SEEK_SECONDS);
      flashSeek(side);
      showControls();
    },
    [handleSeekBy, flashSeek, showControls],
  );

  const { handleSurfacePress: handleSurfaceTap } = useTapControls({
    width: windowWidth,
    onSeek: handleSeek,
    onTogglePlayback: togglePlayback,
    onToggleControls: toggleControls,
  });

  const handleSurfacePress = useCallback(
    (event: GestureResponderEvent) => {
      if (!shouldPlay) {
        return;
      }
      if (holdTriggeredRef.current) {
        holdTriggeredRef.current = false;
        return;
      }
      handleSurfaceTap(event);
    },
    [shouldPlay, handleSurfaceTap],
  );

  const handlePressIn = useCallback(() => {
    holdTriggeredRef.current = false;
    if (holdTimerRef.current !== null) {
      clearTimeout(holdTimerRef.current);
    }
    holdTimerRef.current = setTimeout(() => {
      holdTimerRef.current = null;
      holdTriggeredRef.current = true;
      setHoldPaused(true);
    }, 220);
  }, []);

  const handlePressOut = useCallback(() => {
    if (holdTimerRef.current !== null) {
      clearTimeout(holdTimerRef.current);
      holdTimerRef.current = null;
    }
    setHoldPaused(false);
  }, []);

  const handleFirstFrame = useCallback(() => {
    setHasFirstFrame(true);
  }, []);

  const badges = buildBadges(item, status);

  return (
    <View className="absolute bottom-0 left-0 right-0 top-0 bg-black">
      <VideoView
        player={player}
        style={{ width: "100%", height: "100%" }}
        nativeControls={false}
        contentFit="contain"
        surfaceType="textureView"
        playsInline
        onFirstFrameRender={handleFirstFrame}
      />
      {!hasFirstFrame ? <PosterBackground item={item} /> : null}
      {playerStatus === "error" ? (
        <View
          className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center px-8"
          pointerEvents="none"
        >
          <Text className="text-center text-sm font-semibold text-white">{TEXTS.shorts.playError}</Text>
        </View>
      ) : null}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.shorts.holdToPauseA11y}
        accessibilityState={{ disabled: !shouldPlay }}
        onPress={handleSurfacePress}
        onPressIn={handlePressIn}
        onPressOut={handlePressOut}
        className="absolute bottom-0 left-0 right-0 top-0"
      />
      {seekFeedback ? <SeekFeedback key={seekFeedback.key} side={seekFeedback.side} /> : null}
      {controlsVisible ? (
        <View pointerEvents="box-none" className="absolute bottom-0 left-0 right-0 top-0">
          <PlayerCenterButton
            isPlaying={isPlaying}
            accessibilityLabel={isPlaying ? TEXTS.shorts.pause : TEXTS.shorts.play}
            onPress={togglePlayback}
          />
          <PlayerBottomScrim width={windowWidth} height={bottomScrimHeight} />
          <View
            onTouchStart={() => showControls()}
            className="absolute bottom-0 left-0 right-0 px-4"
            style={{ paddingBottom: 6 }}
          >
            <Text numberOfLines={2} className="text-base font-bold text-white" style={TEXT_SHADOW}>
              {item.title}
            </Text>
            <View className="mt-1.5 flex-row flex-wrap gap-1.5">
              {badges.map((badge) => (
                <View key={badge} className="rounded-full bg-black/50 px-2 py-0.5">
                  <Text className="text-[11px] font-semibold text-white">{badge}</Text>
                </View>
              ))}
            </View>
            <View className="mt-3 flex-row items-center gap-2">
              <MediaActionButtons
                status={status}
                favorite={favorite}
                pendingAction={pendingAction}
                disabled={isPending}
                layout="horizontal"
                variant="overlay"
                onPatch={handlePatch}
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
            {isError ? (
              <Text className="mt-1 text-xs font-medium text-red-300">{TEXTS.detail.saveError}</Text>
            ) : null}
            <View className="mt-1">
              <MediaProgressBar
                progressPct={progressPct}
                color="#3b82f6"
                accessibilityLabel={TEXTS.shorts.seekBarA11y}
                accessibilityText={`${formatClock(positionSecs, "—")} de ${formatClock(durationSecs, "—")}`}
                onScrubStart={handleScrubStart}
                onScrubMove={handleScrubMove}
                onScrubEnd={handleScrubEnd}
                onSeekBy={handleSeekBy}
              />
            </View>
            <View className="flex-row items-center">
              <Text className="text-xs font-medium text-white" style={TEXT_SHADOW}>
                {formatClock(positionSecs, "—")} / {formatClock(durationSecs, "—")}
              </Text>
            </View>
          </View>
        </View>
      ) : null}
    </View>
  );
}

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
  const showPlayer = isActive && item.available;
  const badges = buildBadges(item, item.watchStatus);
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
          <PosterBackground item={item} />
          <View pointerEvents="none" className="absolute bottom-0 left-0 right-0 px-4 pb-7">
            <Text numberOfLines={2} className="text-lg font-bold text-white" style={TEXT_SHADOW}>
              {item.title}
            </Text>
            <View className="mt-2 flex-row flex-wrap gap-1.5">
              {badges.map((badge) => (
                <View key={badge} className="rounded-full bg-neutral-950/70 px-2 py-0.5">
                  <Text className="text-[11px] font-semibold text-white">{badge}</Text>
                </View>
              ))}
            </View>
          </View>
        </>
      )}
      {!item.available ? (
        <View
          className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center"
          pointerEvents="none"
        >
          <Text className="rounded-md bg-neutral-950/80 px-3 py-1.5 text-sm font-semibold text-white">
            {TEXTS.common.unavailable}
          </Text>
        </View>
      ) : null}
    </View>
  );
});
