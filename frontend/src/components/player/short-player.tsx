import { useEvent, useEventListener } from "expo";
import { VideoView, useVideoPlayer } from "expo-video";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Pressable, Text, useWindowDimensions, View, type GestureResponderEvent } from "react-native";
import { FavoriteFeedback, SEEK_SECONDS, SeekFeedback } from "@/components/player/player-controls";
import { ShortControls } from "@/components/player/short-controls";
import { ShortPosterBackground } from "@/components/player/short-poster";
import { TEXTS } from "@/config/texts";
import {
  useControlsVisibility,
  useFavoriteFeedback,
  useScrubChange,
  useSeekFeedback,
  useTapControls,
} from "@/hooks/use-player-controls";
import { useWatchProgressReporter, useWatchStateEditor } from "@/hooks/use-watch-state";
import { useContentWidth } from "@/hooks/use-content-width";
import { mediaStreamUrl } from "@/api";
import type { SeekSide, ShortPlayerProps } from "@/interfaces";

export function ShortPlayer({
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
  const { height: windowHeight } = useWindowDimensions();
  const windowWidth = useContentWidth();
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

  const resolveDuration = useCallback(
    () => (player.duration > 0 ? player.duration : durationRef.current),
    [player],
  );

  const { status: playerStatus } = useEvent(player, "statusChange", { status: player.status });
  const { status, favorite, pendingAction, isPending, isError, handlePatch } = useWatchStateEditor(item);
  const { report, reset: resetReportedProgress } = useWatchProgressReporter(item.id, {
    minDeltaSecs: 0.05,
    requirePositivePosition: true,
  });
  const { isScrubbingRef, setScrubbing } = useScrubChange(onScrubChange);
  const { seekFeedback, flashSeek } = useSeekFeedback();
  const { favoriteFeedbackKey, flashFavorite } = useFavoriteFeedback();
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
    const duration = resolveDuration();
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
      const duration = resolveDuration();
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
    [player, resolveDuration],
  );

  const seekToFraction = useCallback(
    (fraction: number) => {
      const duration = resolveDuration();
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
    [player, clearControlsTimer, resolveDuration],
  );

  const handleScrubStart = useCallback(
    (fraction: number) => {
      setScrubbing(true);
      seekToFraction(fraction);
    },
    [seekToFraction, setScrubbing],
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

  const handleDoubleTap = useCallback(() => {
    if (!favorite && !isPending) {
      handlePatch("favorite", { favorite: true });
    }
    flashFavorite();
    showControls();
  }, [favorite, isPending, handlePatch, flashFavorite, showControls]);

  const { handleSurfacePress: handleSurfaceTap } = useTapControls({
    width: windowWidth,
    onSeek: handleSeek,
    onDoubleTap: handleDoubleTap,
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
      {!hasFirstFrame ? <ShortPosterBackground item={item} /> : null}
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
        <ShortControls
          item={item}
          isPlaying={isPlaying}
          status={status}
          favorite={favorite}
          pendingAction={pendingAction}
          isPending={isPending}
          isError={isError}
          progressPct={progressPct}
          positionSecs={positionSecs}
          durationSecs={durationSecs}
          scrimHeight={bottomScrimHeight}
          sequenceLength={sequenceLength}
          canGoPrev={canGoPrev}
          canGoNext={canGoNext}
          onTogglePlayback={togglePlayback}
          onPatch={handlePatch}
          onDoubleTap={handleDoubleTap}
          onPrev={onPrev}
          onNext={onNext}
          onShowControls={showControls}
          onScrubStart={handleScrubStart}
          onScrubMove={seekToFraction}
          onScrubEnd={handleScrubEnd}
          onSeekBy={handleSeekBy}
        />
      ) : null}
      {favoriteFeedbackKey !== null ? <FavoriteFeedback key={favoriteFeedbackKey} /> : null}
    </View>
  );
}
