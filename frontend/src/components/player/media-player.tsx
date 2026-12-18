import { useEventListener } from "expo";
import { Image } from "expo-image";
import * as ScreenOrientation from "expo-screen-orientation";
import { StatusBar } from "expo-status-bar";
import { useVideoPlayer, VideoView, type VideoPlayerStatus } from "expo-video";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import {
  ActivityIndicator,
  Platform,
  Pressable,
  Text,
  useWindowDimensions,
  View,
  type GestureResponderEvent,
} from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { FadeGradient } from "@/components/media/artwork";
import {
  MediaProgressBar,
  PlayerCenterButton,
  SeekFeedback,
  SEEK_SECONDS,
} from "@/components/player/player-controls";
import { Button } from "@/components/ui/button";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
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
  onEnded?: () => boolean;
  onScrubChange?: (scrubbing: boolean) => void;
}

const CONTROLS_HIDE_DELAY_MS = 3500;
const DOUBLE_TAP_DELAY_MS = 280;
const SIDE_ZONE_RATIO = 0.35;

type TapZone = "left" | "center" | "right";
type SeekSide = "left" | "right";

function formatClock(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) {
    return "0:00";
  }
  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secs = total % 60;
  const pad = (value: number) => String(value).padStart(2, "0");
  if (hours > 0) {
    return `${hours}:${pad(minutes)}:${pad(secs)}`;
  }
  return `${minutes}:${pad(secs)}`;
}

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
  onEnded,
  onScrubChange,
}: MediaPlayerProps) {
  const [initialResume] = useState(() => computeResumePosition(watchState, knownDurationSecs));
  const putMutation = usePutWatchState(id);
  const { autoRotateByAspectRatio } = useAppPreferences();
  const insets = useSafeAreaInsets();
  const { height: windowHeight, width: windowWidth } = useWindowDimensions();
  const bottomScrimHeight = Math.min(420, Math.max(220, windowHeight * 0.5));

  const lastPositionRef = useRef<number>(initialResume);
  const lastDurationRef = useRef<number>(knownDurationSecs ?? watchState.durationSecs ?? 0);
  const lastReportAtRef = useRef(0);
  const lastReportedRef = useRef<{ positionSecs: number; durationSecs: number } | null>(null);
  const hasPlayedRef = useRef(false);
  const endedRef = useRef(false);
  const resumeCheckedRef = useRef(false);
  const hideControlsTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const tapTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const pendingTapZoneRef = useRef<TapZone | null>(null);
  const feedbackTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const orientationAppliedRef = useRef(false);
  const isScrubbingRef = useRef(false);
  const onEndedRef = useRef(onEnded);
  const onScrubChangeRef = useRef(onScrubChange);

  useEffect(() => {
    onEndedRef.current = onEnded;
    onScrubChangeRef.current = onScrubChange;
  });

  const source = useMemo(
    () => ({ uri: mediaStreamUrl(id), useCaching: true }),
    [id],
  );

  const player = useVideoPlayer(source, (instance) => {
    instance.loop = false;
    instance.muted = muted;
    instance.bufferOptions = {
      preferredForwardBufferDuration: 30,
      minBufferForPlayback: 5,
      waitsToMinimizeStalling: true,
    };
    instance.timeUpdateEventInterval = 1;
    if (initialResume > 0) {
      instance.currentTime = initialResume;
    }
  });

  const [playerStatus, setPlayerStatus] = useState<VideoPlayerStatus>(player.status);
  const [playerError, setPlayerError] = useState<string | null>(null);
  const [firstFrameRendered, setFirstFrameRendered] = useState(false);
  const [isRetrying, setIsRetrying] = useState(false);
  const [isPlaying, setIsPlaying] = useState(player.playing);
  const [controlsVisible, setControlsVisible] = useState(true);
  const [currentTime, setCurrentTime] = useState(initialResume);
  const [durationSecs, setDurationSecs] = useState(() => {
    const duration = knownDurationSecs ?? watchState.durationSecs;
    return isPositiveFinite(duration) ? duration : 0;
  });
  const [seekFeedback, setSeekFeedback] = useState<{ side: SeekSide; key: number } | null>(null);
  const [isLandscape, setIsLandscape] = useState(false);

  useEffect(() => {
    if (Platform.OS === "web") {
      return;
    }
    const update = (orientation: ScreenOrientation.Orientation) => {
      setIsLandscape(
        orientation === ScreenOrientation.Orientation.LANDSCAPE_LEFT ||
          orientation === ScreenOrientation.Orientation.LANDSCAPE_RIGHT,
      );
    };
    void ScreenOrientation.getOrientationAsync()
      .then(update)
      .catch(() => undefined);
    const subscription = ScreenOrientation.addOrientationChangeListener((event) => {
      update(event.orientationInfo.orientation);
    });
    return () => {
      subscription.remove();
    };
  }, []);

  useEffect(() => {
    if (autoPlay) {
      if (endedRef.current) {
        endedRef.current = false;
        player.currentTime = 0;
        lastPositionRef.current = 0;
        lastReportedRef.current = null;
      }
      player.play();
      return;
    }
    if (player.playing) {
      player.pause();
    }
  }, [autoPlay, player]);

  useEffect(() => {
    if (!autoPlay) {
      return;
    }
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
  }, [autoPlay]);

  useEffect(() => {
    return () => {
      if (isScrubbingRef.current) {
        isScrubbingRef.current = false;
        onScrubChangeRef.current?.(false);
      }
      if (tapTimerRef.current !== null) {
        clearTimeout(tapTimerRef.current);
        tapTimerRef.current = null;
      }
      if (feedbackTimerRef.current !== null) {
        clearTimeout(feedbackTimerRef.current);
        feedbackTimerRef.current = null;
      }
    };
  }, []);

  const clearControlsTimer = () => {
    if (hideControlsTimerRef.current !== null) {
      clearTimeout(hideControlsTimerRef.current);
      hideControlsTimerRef.current = null;
    }
  };

  const scheduleHideControls = () => {
    clearControlsTimer();
    hideControlsTimerRef.current = setTimeout(() => {
      hideControlsTimerRef.current = null;
      setControlsVisible(false);
    }, CONTROLS_HIDE_DELAY_MS);
  };

  const showControls = () => {
    setControlsVisible(true);
    clearControlsTimer();
    if (player.playing) {
      scheduleHideControls();
    }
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

  const lockScreen = (landscape: boolean) => {
    if (Platform.OS === "web") {
      return;
    }
    setIsLandscape(landscape);
    void ScreenOrientation.lockAsync(
      landscape
        ? ScreenOrientation.OrientationLock.LANDSCAPE
        : ScreenOrientation.OrientationLock.PORTRAIT_UP,
    ).catch(() => undefined);
  };

  const applyTrackOrientation = (size: { width: number; height: number } | null | undefined) => {
    if (orientationAppliedRef.current || !autoRotateByAspectRatio || Platform.OS === "web") {
      return;
    }
    if (!size || !isPositiveFinite(size.width) || !isPositiveFinite(size.height)) {
      return;
    }
    orientationAppliedRef.current = true;
    lockScreen(size.width > size.height);
  };

  const handleRotate = () => {
    lockScreen(!isLandscape);
    showControls();
  };

  const seekBy = (seconds: number, side: SeekSide) => {
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    const max = isPositiveFinite(duration) ? duration : Number.POSITIVE_INFINITY;
    const current = Number.isFinite(player.currentTime)
      ? player.currentTime
      : lastPositionRef.current;
    const target = Math.min(Math.max(0, current + seconds), max);
    player.currentTime = target;
    endedRef.current = false;
    lastPositionRef.current = target;
    setCurrentTime(target);
    setSeekFeedback({ side, key: Date.now() });
    if (feedbackTimerRef.current !== null) {
      clearTimeout(feedbackTimerRef.current);
    }
    feedbackTimerRef.current = setTimeout(() => {
      feedbackTimerRef.current = null;
      setSeekFeedback(null);
    }, 700);
    showControls();
  };

  const resolveZone = (locationX: number): TapZone => {
    const ratio = windowWidth > 0 ? locationX / windowWidth : 0.5;
    if (ratio < SIDE_ZONE_RATIO) {
      return "left";
    }
    if (ratio > 1 - SIDE_ZONE_RATIO) {
      return "right";
    }
    return "center";
  };

  const handleSurfacePress = (event: GestureResponderEvent) => {
    const zone = resolveZone(event.nativeEvent.locationX);
    if (tapTimerRef.current !== null) {
      clearTimeout(tapTimerRef.current);
      tapTimerRef.current = null;
      const pendingZone = pendingTapZoneRef.current;
      pendingTapZoneRef.current = null;
      if (zone !== "center" && zone === pendingZone) {
        seekBy(zone === "left" ? -SEEK_SECONDS : SEEK_SECONDS, zone);
        return;
      }
      if (zone === "center" && pendingZone === "center") {
        togglePlayback();
        return;
      }
      toggleControls();
      return;
    }
    pendingTapZoneRef.current = zone;
    tapTimerRef.current = setTimeout(() => {
      tapTimerRef.current = null;
      pendingTapZoneRef.current = null;
      toggleControls();
    }, DOUBLE_TAP_DELAY_MS);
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

  const seekToFraction = (fraction: number) => {
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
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
    isScrubbingRef.current = true;
    onScrubChangeRef.current?.(true);
    seekToFraction(fraction);
  };

  const handleScrubEnd = () => {
    if (!isScrubbingRef.current) {
      return;
    }
    isScrubbingRef.current = false;
    onScrubChangeRef.current?.(false);
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    if (isPositiveFinite(duration)) {
      reportPosition(lastPositionRef.current, duration, true);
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

  useEventListener(player, "sourceLoad", ({ duration, availableVideoTracks }) => {
    if (isPositiveFinite(duration)) {
      lastDurationRef.current = duration;
      setDurationSecs(duration);
    }
    applyResumeWithDuration(duration);
    const track = availableVideoTracks.find(
      (item) => isPositiveFinite(item.size.width) && isPositiveFinite(item.size.height),
    );
    applyTrackOrientation(player.videoTrack?.size ?? track?.size ?? null);
  });

  useEventListener(player, "videoTrackChange", ({ videoTrack }) => {
    applyTrackOrientation(videoTrack?.size ?? null);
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
    if (status === "readyToPlay") {
      applyTrackOrientation(player.videoTrack?.size ?? null);
    }
  });

  useEventListener(player, "timeUpdate", ({ currentTime: time }) => {
    if (isScrubbingRef.current) {
      return;
    }
    hasPlayedRef.current = true;
    lastPositionRef.current = time;
    setCurrentTime(time);
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    if (isPositiveFinite(duration)) {
      lastDurationRef.current = duration;
      setDurationSecs(duration);
      reportPosition(time, duration);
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
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    const position = player.currentTime;
    lastPositionRef.current = position;
    reportPosition(position, duration, true);
  });

  useEventListener(player, "playToEnd", () => {
    const duration = isPositiveFinite(player.duration) ? player.duration : lastDurationRef.current;
    const position = isPositiveFinite(player.currentTime) ? player.currentTime : lastPositionRef.current;
    reportPosition(position, duration, true);
    endedRef.current = true;
    const advanced = onEndedRef.current?.() ?? false;
    if (advanced) {
      return;
    }
    endedRef.current = false;
    player.currentTime = 0;
    lastPositionRef.current = 0;
    lastReportedRef.current = null;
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
    <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center gap-3 bg-black/60 p-4">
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

  const playedPct =
    durationSecs > 0 ? Math.min(100, Math.max(0, (currentTime / durationSecs) * 100)) : 0;

  return (
    <View className="flex-1 bg-black">
      <StatusBar hidden />
      <VideoView
        player={player}
        style={{ width: "100%", height: "100%" }}
        nativeControls={false}
        contentFit="contain"
        surfaceType="textureView"
        playsInline
        onFirstFrameRender={() => setFirstFrameRendered(true)}
      />
      {posterOverlay}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.showControls}
        onPress={handleSurfacePress}
        className="absolute bottom-0 left-0 right-0 top-0"
      />
      {seekFeedback ? <SeekFeedback key={seekFeedback.key} side={seekFeedback.side} /> : null}
      {controlsVisible ? (
        <View pointerEvents="box-none" className="absolute bottom-0 left-0 right-0 top-0">
          <View
            pointerEvents="none"
            className="absolute left-0 right-0 top-0"
            style={{ height: insets.top + 76 }}
          >
            <FadeGradient id={`player-top-${id}`} direction="up" start="0" opacity={0.6} />
          </View>
          <View
            className="absolute left-0 right-0 top-0 flex-row items-center gap-1"
            style={{
              paddingTop: insets.top + 4,
              paddingLeft: Math.max(4, insets.left),
              paddingRight: Math.max(16, insets.right),
            }}
          >
            {onClose ? (
              <Pressable
                accessibilityRole="button"
                accessibilityLabel={TEXTS.player.exitFullscreen}
                onPress={onClose}
                className="h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
              >
                <Icon name="arrow-left" size={26} color="#ffffff" />
              </Pressable>
            ) : null}
            {title ? (
              <Text
                numberOfLines={1}
                className="flex-1 text-base font-medium text-white"
                style={{
                  textShadowColor: "rgba(0,0,0,0.6)",
                  textShadowOffset: { width: 0, height: 1 },
                  textShadowRadius: 4,
                }}
              >
                {title}
              </Text>
            ) : (
              <View className="flex-1" />
            )}
            <Pressable
              accessibilityRole="button"
              accessibilityLabel={
                isLandscape ? TEXTS.player.rotateToPortrait : TEXTS.player.rotateToLandscape
              }
              onPress={handleRotate}
              className="h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
            >
              <Icon name="screen-rotation" size={26} color="#ffffff" />
            </Pressable>
          </View>
          <PlayerCenterButton
            isPlaying={isPlaying}
            accessibilityLabel={isPlaying ? TEXTS.player.pause : TEXTS.player.play}
            onPress={togglePlayback}
          />
          <View
            pointerEvents="none"
            className="absolute bottom-0 left-0 right-0"
            style={{ height: bottomScrimHeight }}
          >
            <FadeGradient id={`player-bottom-${id}`} start="0" opacity={0.92} />
          </View>
          <View
            onTouchStart={() => showControls()}
            className="absolute bottom-0 left-0 right-0"
            style={{
              paddingBottom: insets.bottom + 10,
              paddingLeft: Math.max(16, insets.left),
              paddingRight: Math.max(16, insets.right),
            }}
          >
            {overlay ? (
              <View onTouchStart={() => showControls()} className="mb-4">
                {overlay}
              </View>
            ) : null}
            <MediaProgressBar
              progressPct={playedPct}
              color="#3b82f6"
              accessibilityLabel={TEXTS.player.seekBar}
              accessibilityText={`${formatClock(currentTime)} de ${formatClock(durationSecs)}`}
              onScrubStart={handleScrubStart}
              onScrubMove={seekToFraction}
              onScrubEnd={handleScrubEnd}
              onSeekBy={(delta) => seekBy(delta, delta < 0 ? "left" : "right")}
            />
            <View className="mt-0.5 flex-row items-center">
              <Text
                className="text-xs font-medium text-white"
                style={{
                  textShadowColor: "rgba(0,0,0,0.6)",
                  textShadowOffset: { width: 0, height: 1 },
                  textShadowRadius: 4,
                }}
              >
                {formatClock(currentTime)} / {formatClock(durationSecs)}
              </Text>
            </View>
          </View>
        </View>
      ) : null}
      {errorOverlay}
    </View>
  );
}
