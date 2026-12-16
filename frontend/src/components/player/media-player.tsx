import { useEventListener } from "expo";
import { Image } from "expo-image";
import { useVideoPlayer, VideoView, type VideoPlayerStatus } from "expo-video";
import { useEffect, useRef, useState, type ComponentRef } from "react";
import { ActivityIndicator, Platform, Pressable, Text, View } from "react-native";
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
  fill?: boolean;
  muted?: boolean;
  nativeControls?: boolean;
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
  fill = false,
  muted = false,
  nativeControls = true,
}: MediaPlayerProps) {
  const [initialResume] = useState(() => computeResumePosition(watchState, knownDurationSecs));
  const effectiveMuted = muted || (fill && Platform.OS === "web");
  const putMutation = usePutWatchState(id);

  const lastPositionRef = useRef<number>(initialResume);
  const lastDurationRef = useRef<number>(knownDurationSecs ?? watchState.durationSecs ?? 0);
  const lastReportAtRef = useRef(0);
  const lastReportedRef = useRef<{ positionSecs: number; durationSecs: number } | null>(null);
  const hasPlayedRef = useRef(false);
  const resumeCheckedRef = useRef(false);
  const videoViewRef = useRef<ComponentRef<typeof VideoView>>(null);

  const player = useVideoPlayer(mediaStreamUrl(id), (instance) => {
    instance.loop = false;
    instance.muted = effectiveMuted;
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

  useEffect(() => {
    if (autoPlay && playerStatus === "readyToPlay") {
      player.play();
    }
  }, [autoPlay, player, playerStatus]);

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

  useEventListener(player, "playingChange", ({ isPlaying }) => {
    if (isPlaying) {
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

  return (
    <View className={fill ? "absolute bottom-0 left-0 right-0 top-0" : "w-full gap-2"}>
      <View
        className={
          fill ? "h-full w-full overflow-hidden bg-black" : "aspect-video w-full overflow-hidden rounded-xl bg-black"
        }
      >
        <VideoView
          ref={videoViewRef}
          player={player}
          style={{ width: "100%", height: "100%" }}
          nativeControls={nativeControls}
          contentFit={fill ? "cover" : "contain"}
          surfaceType="surfaceView"
          playsInline
          fullscreenOptions={{ enable: true }}
          onFirstFrameRender={() => setFirstFrameRendered(true)}
        />
        {showPoster ? (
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
        ) : null}
        {fill && !playerError ? (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={TEXTS.detail.fullscreen}
            onPress={() => void videoViewRef.current?.enterFullscreen().catch(() => undefined)}
            className="absolute right-4 bottom-4 h-10 w-10 items-center justify-center rounded-full border border-white/40 bg-white/60 backdrop-blur-sm active:opacity-80 dark:border-white/20 dark:bg-neutral-900/60"
          >
            <Icon name="fullscreen" size={20} color="#737373" />
          </Pressable>
        ) : null}
        {playerError ? (
          <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center gap-3 bg-neutral-950/85 p-4">
            <Text className="text-center text-base font-semibold text-white">{TEXTS.player.playErrorTitle}</Text>
            <Text numberOfLines={3} className="text-center text-sm text-neutral-200">
              {playerError}
            </Text>
            <Button size="sm" onPress={() => void handleRetry()} loading={isRetrying} disabled={isRetrying}>
              {TEXTS.common.retry}
            </Button>
          </View>
        ) : null}
      </View>
    </View>
  );
}
