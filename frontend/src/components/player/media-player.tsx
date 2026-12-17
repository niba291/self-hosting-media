import { useEventListener } from "expo";
import { Image } from "expo-image";
import { StatusBar } from "expo-status-bar";
import { useVideoPlayer, VideoView, type VideoPlayerStatus } from "expo-video";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { ActivityIndicator, Pressable, Text, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { Button } from "@/components/ui/button";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { usePutWatchState } from "@/hooks/use-watch-state";
import {
  mediaStreamUrl,
  mediaThumbnailUrl,
  putWatchState,
  type WatchState,
} from "@/utils/api";

export interface MediaPlayerProps {
  id: number;
  watchState: WatchState;
  knownDurationSecs?: number | null;
  title?: string;
  autoPlay?: boolean;
  muted?: boolean;
  onClose?: () => void;
  overlay?: ReactNode;
}

const CONTROLS_HIDE_DELAY_MS = 3500;

function isPositiveFinite(value: number | null | undefined): value is number {
  return typeof value === "number" && Number.isFinite(value) && value > 0;
}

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

export function MediaPlayer({
  id,
  watchState,
  knownDurationSecs,
  title,
  autoPlay = false,
  muted = false,
  onClose,
  overlay,
}: MediaPlayerProps) {
  const [initialResume] = useState(() => computeResumePosition(watchState, knownDurationSecs));
  const putMutation = usePutWatchState(id);
  const insets = useSafeAreaInsets();

  const lastPositionRef = useRef<number>(initialResume);
  const lastDurationRef = useRef<number>(knownDurationSecs ?? watchState.durationSecs ?? 0);
  const lastReportAtRef = useRef(0);
  const lastReportedRef = useRef<{ positionSecs: number; durationSecs: number } | null>(null);
  const hasPlayedRef = useRef(false);
  const resumeCheckedRef = useRef(false);
  const hideControlsTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const player = useVideoPlayer(mediaStreamUrl(id), (instance) => {
    instance.loop = false;
    instance.muted = muted;
    instance.bufferOptions = {
      preferredForwardBufferDuration: 60,
      minBufferForPlayback: 10,
      waitsToMinimizeStalling: true,
    };
    instance.timeUpdateEventInterval = 10;
    if (initialResume > 0) {
      instance.currentTime = initialResume;
    }
    if (autoPlay) {
      instance.play();
    }
  });

  const [playerStatus, setPlayerStatus] = useState<VideoPlayerStatus>(player.status);
  const [playerError, setPlayerError] = useState<string | null>(null);
  const [firstFrameRendered, setFirstFrameRendered] = useState(false);
  const [isRetrying, setIsRetrying] = useState(false);
  const [isPlaying, setIsPlaying] = useState(player.playing);
  const [controlsVisible, setControlsVisible] = useState(true);

  useEffect(() => {
    if (autoPlay && playerStatus === "readyToPlay") {
      player.play();
    }
  }, [autoPlay, player, playerStatus]);

  useEffect(() => {
    hideControlsTimerRef.current = setTimeout(() => {
      hideControlsTimerRef.current = null;
      setControlsVisible(false);
    }, CONTROLS_HIDE_DELAY_MS);
    return () => {
      if (hideControlsTimerRef.current !== null) {
        clearTimeout(hideControlsTimerRef.current);
        hideControlsTimerRef.current = null;
      }
    };
  }, []);

  const clearControlsTimer = () => {
    if (hideControlsTimerRef.current !== null) {
      clearTimeout(hideControlsTimerRef.current);
      hideControlsTimerRef.current = null;
    }
  };

  const showControls = () => {
    setControlsVisible(true);
    clearControlsTimer();
    hideControlsTimerRef.current = setTimeout(() => {
      hideControlsTimerRef.current = null;
      setControlsVisible(false);
    }, CONTROLS_HIDE_DELAY_MS);
  };

  const hideControls = () => {
    clearControlsTimer();
    setControlsVisible(false);
  };

  const toggleControls = () => {
    if (controlsVisible) {
      hideControls();
      return;
    }
    showControls();
  };

  const togglePlayback = () => {
    if (player.playing) {
      player.pause();
    } else {
      player.play();
    }
    showControls();
  };

  const reportPosition = (positionSecs: number, durationSecs: number, force = false) => {
    if (!Number.isFinite(positionSecs) || positionSecs < 0 || !isPositiveFinite(durationSecs)) {
      return;
    }
    const now = Date.now();
    if (!force && now - lastReportAtRef.current < 9_000) {
      return;
    }
    const last = lastReportedRef.current;
    if (
      last &&
      Math.abs(positionSecs - last.positionSecs) < 1 &&
      Math.abs(durationSecs - last.durationSecs) < 1
    ) {
      return;
    }
    lastReportAtRef.current = now;
    lastReportedRef.current = { positionSecs, durationSecs };
    putMutation.mutate({ positionSecs, durationSecs });
  };

  const applyResumeWithDuration = (durationSecs: number) => {
    if (resumeCheckedRef.current) {
      return;
    }
    if (!isPositiveFinite(durationSecs)) {
      return;
    }
    resumeCheckedRef.current = true;
    lastDurationRef.current = durationSecs;
    const target = initialResume >= durationSecs * 0.95 ? 0 : initialResume;
    player.currentTime = target;
    lastPositionRef.current = target;
  };

  useEventListener(player, "sourceLoad", ({ duration }) => {
    if (isPositiveFinite(duration)) {
      lastDurationRef.current = duration;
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
    }
    if (status === "readyToPlay" || status === "loading") {
      applyResumeWithDuration(player.duration);
    }
  });

  useEventListener(player, "timeUpdate", ({ currentTime }) => {
    hasPlayedRef.current = true;
    lastPositionRef.current = currentTime;
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    if (isPositiveFinite(duration)) {
      lastDurationRef.current = duration;
      reportPosition(currentTime, duration);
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
      }
      return;
    }
    if (!hasPlayedRef.current) {
      return;
    }
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    const position = player.currentTime;
    lastPositionRef.current = position;
    reportPosition(position, duration, true);
  });

  useEventListener(player, "playToEnd", () => {
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    const position = isPositiveFinite(player.currentTime) ? player.currentTime : lastPositionRef.current;
    reportPosition(position, duration, true);
  });

  useEffect(() => {
    return () => {
      if (!hasPlayedRef.current) {
        return;
      }
      let position = lastPositionRef.current;
      let duration = lastDurationRef.current;
      try {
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
      if (!Number.isFinite(position) || position < 0 || !isPositiveFinite(duration)) {
        return;
      }
      const last = lastReportedRef.current;
      if (
        last &&
        Math.abs(position - last.positionSecs) < 1 &&
        Math.abs(duration - last.durationSecs) < 1
      ) {
        return;
      }
      void putWatchState(id, position, duration).catch(() => undefined);
    };
  }, [id, player]);

  const handleRetry = async () => {
    if (isRetrying) {
      return;
    }
    setIsRetrying(true);
    setPlayerError(null);
    setFirstFrameRendered(false);
    setPlayerStatus("loading");
    resumeCheckedRef.current = false;
    try {
      await player.replaceAsync(mediaStreamUrl(id));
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

  const showPoster = !firstFrameRendered && playerStatus !== "error";
  const showLoading = (playerStatus === "idle" || playerStatus === "loading") && !playerError;

  const posterOverlay = showPoster ? (
    <View pointerEvents="none" className="absolute bottom-0 left-0 right-0 top-0">
      <Image
        source={{ uri: mediaThumbnailUrl(id) }}
        style={{ width: "100%", height: "100%" }}
        contentFit="cover"
        transition={200}
        accessibilityLabel={title ? TEXTS.player.coverOf(title) : TEXTS.player.cover}
      />
      {showLoading ? (
        <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center gap-2 bg-neutral-950/40">
          <ActivityIndicator size="large" color="#ffffff" />
          <Text className="text-sm font-medium text-white">{TEXTS.player.loadingVideo}</Text>
        </View>
      ) : null}
    </View>
  ) : null;

  const errorOverlay = playerError ? (
    <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center gap-3 bg-neutral-950/85 p-4">
      <Text className="text-center text-base font-semibold text-white">{TEXTS.player.playErrorTitle}</Text>
      <Text numberOfLines={3} className="text-center text-sm text-neutral-200">
        {playerError}
      </Text>
      <View className="flex-row gap-2">
        <Button size="sm" onPress={() => void handleRetry()} loading={isRetrying} disabled={isRetrying}>
          {TEXTS.common.retry}
        </Button>
        {onClose ? (
          <Button size="sm" variant="secondary" onPress={onClose}>
            {TEXTS.common.back}
          </Button>
        ) : null}
      </View>
    </View>
  ) : null;

  return (
    <View className="flex-1 bg-black">
      <StatusBar hidden />
      <VideoView
        player={player}
        style={{ width: "100%", height: "100%" }}
        nativeControls={false}
        contentFit="contain"
        surfaceType="surfaceView"
        playsInline
        onFirstFrameRender={() => setFirstFrameRendered(true)}
      />
      {posterOverlay}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.showControls}
        onPress={toggleControls}
        className="absolute bottom-0 left-0 right-0 top-0"
      />
      {controlsVisible ? (
        <View pointerEvents="box-none" className="absolute bottom-0 left-0 right-0 top-0">
          {onClose ? (
            <Pressable
              accessibilityRole="button"
              accessibilityLabel={TEXTS.player.exitFullscreen}
              onPress={onClose}
              className="absolute left-4 h-10 w-10 items-center justify-center rounded-full border border-white/30 bg-neutral-950/60 active:opacity-80"
              style={{ top: insets.top + 12 }}
            >
              <Icon name="x" size={20} color="#ffffff" />
            </Pressable>
          ) : null}
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={isPlaying ? TEXTS.player.pause : TEXTS.player.play}
            onPress={togglePlayback}
            className="absolute right-4 h-10 w-10 items-center justify-center rounded-full border border-white/30 bg-neutral-950/60 active:opacity-80"
            style={{ top: insets.top + 12 }}
          >
            <Icon name={isPlaying ? "pause" : "play"} size={20} color="#ffffff" />
          </Pressable>
          {overlay ? (
            <View
              onTouchStart={() => showControls()}
              className="absolute left-4 right-4 rounded-2xl border border-neutral-200 bg-white/95 p-4 dark:border-neutral-800 dark:bg-neutral-900/95"
              style={{ bottom: insets.bottom + 16 }}
            >
              {overlay}
            </View>
          ) : null}
        </View>
      ) : null}
      {errorOverlay}
    </View>
  );
}
