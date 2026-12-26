import { useEventListener } from "expo";
import { useVideoPlayer, type VideoPlayerStatus } from "expo-video";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { SEEK_SECONDS } from "@/components/player/player-controls";
import { TEXTS } from "@/config/texts";
import {
  useControlsVisibility,
  useFavoriteFeedback,
  useScrubChange,
  useSeekFeedback,
  useTapControls,
} from "@/hooks/use-player-controls";
import { useWatchProgressReporter } from "@/hooks/use-watch-state";
import { mediaStreamUrl } from "@/api";
import type { SeekSide, UseMediaPlayerOptions, UseMediaPlayerResult, WatchState } from "@/interfaces";
import { isPositiveFinite } from "@/utils/number";

function computeResumePosition(watchState: WatchState, knownDurationSecs?: number | null): number {
  if (watchState.status === "watched") {
    return 0;
  }
  const position = watchState.positionSecs;
  if (!isPositiveFinite(position)) {
    return 0;
  }
  const duration = knownDurationSecs ?? watchState.durationSecs;
  if (isPositiveFinite(duration) && position >= duration * 0.95) {
    return 0;
  }
  return position;
}

export function useMediaPlayer({
  id,
  watchState,
  knownDurationSecs,
  autoPlay = false,
  muted = false,
  playerWidth,
  onEnded,
  onScrubChange,
  onDoubleTap,
}: UseMediaPlayerOptions): UseMediaPlayerResult {
  const [initialResume] = useState(() => computeResumePosition(watchState, knownDurationSecs));
  const lastPositionRef = useRef<number>(initialResume);
  const lastDurationRef = useRef<number>(knownDurationSecs ?? watchState.durationSecs ?? 0);
  const hasPlayedRef = useRef(false);
  const endedRef = useRef(false);
  const resumeCheckedRef = useRef(false);
  const onEndedRef = useRef(onEnded);

  useEffect(() => {
    onEndedRef.current = onEnded;
  });

  const source = useMemo(() => ({ uri: mediaStreamUrl(id) }), [id]);

  const player = useVideoPlayer(source, (instance) => {
    instance.loop = false;
    instance.muted = muted;
    instance.bufferOptions = {
      preferredForwardBufferDuration: 6,
      minBufferForPlayback: 2,
      waitsToMinimizeStalling: true,
    };
    instance.timeUpdateEventInterval = 1;
    if (initialResume > 0) {
      instance.currentTime = initialResume;
    }
  });

  const resolveDuration = () =>
    isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;

  const { report, reset: resetReportedProgress } = useWatchProgressReporter(id, {
    minIntervalMs: 9_000,
    minDeltaSecs: 1,
  });
  const { isScrubbingRef, setScrubbing } = useScrubChange(onScrubChange);
  const { seekFeedback, flashSeek } = useSeekFeedback();
  const { favoriteFeedbackKey, flashFavorite } = useFavoriteFeedback();

  const [playerStatus, setPlayerStatus] = useState<VideoPlayerStatus>(player.status);
  const [playerError, setPlayerError] = useState<string | null>(null);
  const [firstFrameRendered, setFirstFrameRendered] = useState(false);
  const [isRetrying, setIsRetrying] = useState(false);
  const [isPlaying, setIsPlaying] = useState(player.playing);
  const [currentTime, setCurrentTime] = useState(initialResume);
  const [durationSecs, setDurationSecs] = useState(() => {
    const duration = knownDurationSecs ?? watchState.durationSecs;
    return isPositiveFinite(duration) ? duration : 0;
  });
  const handleFirstFrameRendered = useCallback(() => {
    setFirstFrameRendered(true);
  }, []);
  const {
    controlsVisible,
    setControlsVisible,
    clearControlsTimer,
    scheduleHideControls,
    showControls,
    toggleControls,
  } = useControlsVisibility(isPlaying);

  useEffect(() => {
    if (autoPlay) {
      if (endedRef.current) {
        endedRef.current = false;
        player.currentTime = 0;
        lastPositionRef.current = 0;
        resetReportedProgress();
      }
      player.play();
      return;
    }
    if (player.playing) {
      player.pause();
    }
  }, [autoPlay, player, resetReportedProgress]);

  useEffect(() => {
    if (!autoPlay) {
      return;
    }
    scheduleHideControls();
    return clearControlsTimer;
  }, [autoPlay, clearControlsTimer, scheduleHideControls]);

  const togglePlayback = () => {
    if (player.playing) {
      player.pause();
    } else {
      player.play();
    }
    showControls();
  };

  const seekBy = (seconds: number, side: SeekSide) => {
    const duration = resolveDuration();
    const max = isPositiveFinite(duration) ? duration : Number.POSITIVE_INFINITY;
    const current = Number.isFinite(player.currentTime)
      ? player.currentTime
      : lastPositionRef.current;
    const target = Math.min(Math.max(0, current + seconds), max);
    player.currentTime = target;
    endedRef.current = false;
    lastPositionRef.current = target;
    setCurrentTime(target);
    flashSeek(side);
    showControls();
  };

  const handleSeek = (side: SeekSide) => {
    seekBy(side === "left" ? -SEEK_SECONDS : SEEK_SECONDS, side);
  };

  const { handleSurfacePress } = useTapControls({
    width: playerWidth,
    onSeek: handleSeek,
    onDoubleTap: () => {
      onDoubleTap?.();
      flashFavorite();
      showControls();
    },
    onToggleControls: toggleControls,
  });

  const seekToFraction = (fraction: number) => {
    const duration = resolveDuration();
    if (!isPositiveFinite(duration)) {
      return;
    }
    const target = Math.min(Math.max(fraction, 0), 1) * duration;
    player.currentTime = target;
    endedRef.current = false;
    lastPositionRef.current = target;
    setCurrentTime(target);
    clearControlsTimer();
  };

  const handleScrubStart = (fraction: number) => {
    setScrubbing(true);
    seekToFraction(fraction);
  };

  const handleScrubEnd = () => {
    if (!isScrubbingRef.current) {
      return;
    }
    setScrubbing(false);
    const duration = resolveDuration();
    if (isPositiveFinite(duration)) {
      report(lastPositionRef.current, duration, true);
    }
    showControls();
  };

  const applyResumeWithDuration = (duration: number) => {
    if (resumeCheckedRef.current) {
      return;
    }
    if (!isPositiveFinite(duration)) {
      return;
    }
    resumeCheckedRef.current = true;
    lastDurationRef.current = duration;
    setDurationSecs(duration);
    const target = initialResume >= duration * 0.95 ? 0 : initialResume;
    player.currentTime = target;
    lastPositionRef.current = target;
    setCurrentTime(target);
  };

  useEventListener(player, "sourceLoad", ({ duration }) => {
    if (isPositiveFinite(duration)) {
      lastDurationRef.current = duration;
      setDurationSecs(duration);
    }
    applyResumeWithDuration(duration);
  });

  useEventListener(player, "statusChange", ({ status, error }) => {
    setPlayerStatus(status);
    if (status === "error") {
      setPlayerError(error?.message ?? TEXTS.player.loadVideoError);
      return;
    }
    if (status === "readyToPlay" || status === "loading") {
      setPlayerError(null);
      applyResumeWithDuration(player.duration);
    }
  });

  useEventListener(player, "timeUpdate", ({ currentTime: time }) => {
    if (isScrubbingRef.current) {
      return;
    }
    hasPlayedRef.current = true;
    lastPositionRef.current = time;
    setCurrentTime(time);
    const duration = resolveDuration();
    if (isPositiveFinite(duration)) {
      lastDurationRef.current = duration;
      setDurationSecs(duration);
      report(time, duration);
    }
  });

  useEventListener(player, "playingChange", ({ isPlaying: playing }) => {
    setIsPlaying(playing);
    if (playing) {
      hasPlayedRef.current = true;
      if (Number.isFinite(player.currentTime) && player.currentTime >= 0) {
        lastPositionRef.current = player.currentTime;
      }
      if (isPositiveFinite(player.duration)) {
        lastDurationRef.current = player.duration;
        setDurationSecs(player.duration);
      }
      setControlsVisible(true);
      scheduleHideControls();
      return;
    }
    if (!hasPlayedRef.current) {
      return;
    }
    clearControlsTimer();
    setControlsVisible(true);
    const duration = resolveDuration();
    const position = player.currentTime;
    lastPositionRef.current = position;
    report(position, duration, true);
  });

  useEventListener(player, "playToEnd", () => {
    const duration = resolveDuration();
    const position = isPositiveFinite(player.currentTime) ? player.currentTime : lastPositionRef.current;
    report(position, duration, true);
    endedRef.current = true;
    const advanced = onEndedRef.current?.() ?? false;
    if (advanced) {
      return;
    }
    endedRef.current = false;
    player.currentTime = 0;
    lastPositionRef.current = 0;
    resetReportedProgress();
    setCurrentTime(0);
    player.play();
  });

  useEffect(() => {
    return () => {
      if (!hasPlayedRef.current) {
        return;
      }
      let position = lastPositionRef.current;
      let duration = lastDurationRef.current;
      try {
        player.pause();
        if (Number.isFinite(player.currentTime) && player.currentTime >= 0 && player.currentTime > 0) {
          position = player.currentTime;
        }
        if (isPositiveFinite(player.duration)) {
          duration = player.duration;
        }
      } catch {
        position = lastPositionRef.current;
        duration = lastDurationRef.current;
      }
      report(position, duration, true);
    };
  }, [player, report]);

  const handleRetry = async () => {
    if (isRetrying) {
      return;
    }
    setIsRetrying(true);
    setPlayerError(null);
    setFirstFrameRendered(false);
    setPlayerStatus("loading");
    resumeCheckedRef.current = false;
    endedRef.current = false;
    try {
      await player.replaceAsync(source);
      if (autoPlay) {
        player.play();
      }
    } catch {
      setPlayerError(TEXTS.player.loadVideoError);
      setPlayerStatus("error");
    } finally {
      setIsRetrying(false);
    }
  };

  return {
    player,
    playerStatus,
    playerError,
    firstFrameRendered,
    handleFirstFrameRendered,
    isRetrying,
    isPlaying,
    currentTime,
    durationSecs,
    controlsVisible,
    seekFeedback,
    favoriteFeedbackKey,
    showControls,
    togglePlayback,
    seekBy,
    handleSurfacePress,
    seekToFraction,
    handleScrubStart,
    handleScrubEnd,
    handleRetry,
  };
}
