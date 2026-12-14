import { useEvent, useEventListener } from "expo";
import { Image } from "expo-image";
import { VideoView, useVideoPlayer } from "expo-video";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Dimensions, PanResponder, Pressable, Text, View, type GestureResponderEvent } from "react-native";
import type { ReportShortProgress } from "@/hooks/use-shorts";
import { mediaStreamUrl, mediaThumbnailUrl, type MediaSummary, type WatchStatus } from "@/utils/api";

const WATCH_LABELS: Partial<Record<WatchStatus, string>> = {
  watching: "Viendo",
  watched: "Visto",
  dropped: "Abandonado",
};

export interface ShortItemProps {
  item: MediaSummary;
  height: number;
  isActive: boolean;
  isInWindow: boolean;
  isFocused: boolean;
  muted: boolean;
  onToggleMuted: () => void;
  onReportProgress: ReportShortProgress;
  onEnded?: () => boolean;
}

interface ShortPlayerProps {
  item: MediaSummary;
  isActive: boolean;
  isFocused: boolean;
  muted: boolean;
  onToggleMuted: () => void;
  onReportProgress: ReportShortProgress;
  onEnded?: () => boolean;
}

function formatClock(seconds: number | null): string {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) {
    return "—";
  }
  const total = Math.round(seconds);
  const minutes = Math.floor(total / 60);
  const secs = total % 60;
  return `${minutes}:${String(secs).padStart(2, "0")}`;
}

function PosterBackground({ item }: { item: MediaSummary }) {
  const [failedId, setFailedId] = useState<number | null>(null);

  if (!item.available || failedId === item.id) {
    return (
      <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center bg-neutral-900">
        <Text className="text-4xl text-neutral-500">▶</Text>
      </View>
    );
  }

  return (
    <View className="absolute bottom-0 left-0 right-0 top-0 bg-neutral-900">
      <Image
        source={{ uri: mediaThumbnailUrl(item.id) }}
        style={{ width: "100%", height: "100%" }}
        contentFit="contain"
        transition={200}
        recyclingKey={String(item.id)}
        onError={() => setFailedId(item.id)}
        accessibilityLabel={item.title}
      />
    </View>
  );
}

function ShortPlayer({ item, isActive, isFocused, muted, onToggleMuted, onReportProgress, onEnded }: ShortPlayerProps) {
  const shouldPlay = isActive && isFocused;
  const [holdPaused, setHoldPaused] = useState(false);
  const [hasFirstFrame, setHasFirstFrame] = useState(false);
  const [progressPct, setProgressPct] = useState(0);
  const positionRef = useRef(0);
  const durationRef = useRef(item.durationSecs ?? 0);
  const lastReportedRef = useRef<{ positionSecs: number; durationSecs: number } | null>(null);
  const barWidthRef = useRef(0);
  const holdTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const lastTapRef = useRef<{ time: number; side: "left" | "right" } | null>(null);
  const [seekFlash, setSeekFlash] = useState<{ side: "left" | "right"; text: string; id: number } | null>(null);
  const reportRef = useRef(onReportProgress);
  const onEndedRef = useRef(onEnded);

  const player = useVideoPlayer({ uri: mediaStreamUrl(item.id) }, (instance) => {
    instance.loop = false;
    instance.muted = true;
    instance.timeUpdateEventInterval = 0.25;
    instance.currentTime = 0;
  });

  const { isPlaying } = useEvent(player, "playingChange", { isPlaying: player.playing });
  const { status } = useEvent(player, "statusChange", { status: player.status });

  useEffect(() => {
    reportRef.current = onReportProgress;
    onEndedRef.current = onEnded;
  });

  const reportProgress = useCallback(() => {
    const positionSecs = positionRef.current;
    const durationSecs = durationRef.current;
    if (!(positionSecs > 0) || !(durationSecs > 0)) {
      return;
    }
    const last = lastReportedRef.current;
    if (
      last !== null &&
      Math.abs(last.positionSecs - positionSecs) < 0.05 &&
      Math.abs(last.durationSecs - durationSecs) < 0.05
    ) {
      return;
    }
    lastReportedRef.current = { positionSecs, durationSecs };
    reportRef.current(item.id, positionSecs, durationSecs);
  }, [item.id]);

  useEventListener(player, "timeUpdate", ({ currentTime }) => {
    positionRef.current = currentTime;
    const duration = player.duration > 0 ? player.duration : durationRef.current;
    if (duration > 0) {
      durationRef.current = duration;
    }
    setProgressPct(duration > 0 ? Math.min(100, Math.max(0, (currentTime / duration) * 100)) : 0);
  });

  useEventListener(player, "playToEnd", () => {
    reportProgress();
    const advanced = onEndedRef.current?.() ?? false;
    if (!advanced) {
      player.currentTime = 0;
      positionRef.current = 0;
      lastReportedRef.current = null;
      setProgressPct(0);
      player.play();
    }
  });

  useEffect(() => {
    player.muted = muted;
  }, [player, muted]);

  useEffect(() => {
    if (shouldPlay && !holdPaused) {
      player.play();
      return;
    }
    player.pause();
    if (Number.isFinite(player.currentTime)) {
      positionRef.current = player.currentTime;
    }
    if (player.duration > 0) {
      durationRef.current = player.duration;
    }
    reportProgress();
  }, [player, reportProgress, shouldPlay, holdPaused]);

  useEffect(() => {
    return () => {
      reportProgress();
    };
  }, [reportProgress]);

  const handleSeekBy = useCallback(
    (deltaSecs: number) => {
      const duration = player.duration > 0 ? player.duration : durationRef.current;
      if (!(duration > 0)) {
        return;
      }
      const next = Math.min(Math.max(player.currentTime + deltaSecs, 0), duration);
      player.currentTime = next;
      positionRef.current = next;
      setProgressPct((next / duration) * 100);
    },
    [player],
  );

  const seekFromLocationX = useCallback(
    (locationX: number) => {
      const width = barWidthRef.current;
      const duration = player.duration > 0 ? player.duration : durationRef.current;
      if (!(width > 0) || !(duration > 0)) {
        return;
      }
      const fraction = Math.min(Math.max(locationX / width, 0), 1);
      const next = fraction * duration;
      player.currentTime = next;
      positionRef.current = next;
      setProgressPct(fraction * 100);
    },
    [player],
  );

  const barPanResponder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onStartShouldSetPanResponderCapture: () => true,
        onMoveShouldSetPanResponder: () => true,
        onPanResponderGrant: (event) => seekFromLocationX(event.nativeEvent.locationX),
        onPanResponderMove: (event) => seekFromLocationX(event.nativeEvent.locationX),
        onPanResponderTerminationRequest: () => false,
      }),
    [seekFromLocationX],
  );

  const handlePress = useCallback(
    (event: GestureResponderEvent) => {
      if (!shouldPlay) {
        return;
      }
      const width = Dimensions.get("window").width;
      const side: "left" | "right" = event.nativeEvent.locationX < width / 2 ? "left" : "right";
      const now = Date.now();
      const last = lastTapRef.current;
      if (last !== null && now - last.time < 300 && last.side === side) {
        lastTapRef.current = null;
        handleSeekBy(side === "left" ? -10 : 10);
        setSeekFlash({ side, text: side === "left" ? "−10s" : "+10s", id: now });
        return;
      }
      lastTapRef.current = { time: now, side };
    },
    [shouldPlay, handleSeekBy],
  );

  const handlePressIn = useCallback(() => {
    if (holdTimerRef.current !== null) {
      clearTimeout(holdTimerRef.current);
    }
    holdTimerRef.current = setTimeout(() => {
      holdTimerRef.current = null;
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

  useEffect(() => {
    if (!seekFlash) {
      return;
    }
    const timer = setTimeout(() => setSeekFlash(null), 600);
    return () => clearTimeout(timer);
  }, [seekFlash]);

  useEffect(() => {
    return () => {
      if (holdTimerRef.current !== null) {
        clearTimeout(holdTimerRef.current);
      }
    };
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
      {!hasFirstFrame ? <PosterBackground item={item} /> : null}
      {status === "error" ? (
        <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center px-8" pointerEvents="none">
          <Text className="text-center text-sm font-semibold text-white">No se pudo reproducir este short</Text>
        </View>
      ) : null}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel="Mantener presionado para pausar. Doble toque a los lados para adelantar o retroceder"
        accessibilityState={{ disabled: !shouldPlay }}
        onPress={handlePress}
        onPressIn={handlePressIn}
        onPressOut={handlePressOut}
        className="absolute bottom-0 left-0 right-0 top-0"
      />
      {isActive && !isPlaying ? (
        <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center" pointerEvents="none">
          <Text className="text-5xl text-white/90">▶</Text>
        </View>
      ) : null}
      {isActive ? (
        <View className="absolute right-4 top-24 gap-3">
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={muted ? "Activar sonido" : "Silenciar video"}
            accessibilityState={{ selected: !muted }}
            onPress={onToggleMuted}
            className="h-10 w-10 items-center justify-center rounded-full bg-neutral-950/60 active:bg-neutral-950/80"
          >
            <Text className="text-base">{muted ? "🔇" : "🔊"}</Text>
          </Pressable>
        </View>
      ) : null}
      {seekFlash ? (
        <View
          key={seekFlash.id}
          pointerEvents="none"
          className={`absolute top-1/2 h-16 w-16 items-center justify-center rounded-full bg-neutral-950/60 ${seekFlash.side === "left" ? "left-8" : "right-8"}`}
        >
          <Text className="text-sm font-bold text-white">{seekFlash.text}</Text>
        </View>
      ) : null}
      <View
        accessibilityRole="adjustable"
        accessibilityLabel="Buscar en el video"
        accessibilityValue={{
          min: 0,
          max: 100,
          now: Math.round(progressPct),
          text: `${formatClock(positionRef.current)} de ${formatClock(durationRef.current || item.durationSecs)}`,
        }}
        onAccessibilityAction={(event) => {
          if (event.nativeEvent.actionName === "increment") {
            handleSeekBy(10);
          } else if (event.nativeEvent.actionName === "decrement") {
            handleSeekBy(-10);
          }
        }}
        onLayout={(event) => {
          barWidthRef.current = event.nativeEvent.layout.width;
        }}
        className="absolute bottom-0 left-0 right-0 h-6 justify-end"
        {...barPanResponder.panHandlers}
      >
        <View className="h-1 bg-white/30">
          <View className="h-1 bg-blue-500" style={{ width: `${progressPct}%` }} />
        </View>
      </View>
    </View>
  );
}

export function ShortItem({
  item,
  height,
  isActive,
  isInWindow,
  isFocused,
  muted,
  onToggleMuted,
  onReportProgress,
  onEnded,
}: ShortItemProps) {
  const showPlayer = isInWindow && item.available;
  const badges: string[] = ["Short"];
  if (item.durationSecs !== null) {
    badges.push(formatClock(item.durationSecs));
  }
  if (item.nsfw) {
    badges.push("NSFW");
  }
  const watchLabel = WATCH_LABELS[item.watchStatus];
  if (watchLabel) {
    badges.push(watchLabel);
  }
  if (item.progressPct > 0) {
    badges.push(`${Math.round(item.progressPct)}% visto`);
  }
  for (const tag of item.tags.slice(0, 2)) {
    badges.push(tag);
  }

  return (
    <View style={{ height }} className="relative overflow-hidden bg-black">
      {showPlayer ? (
        <ShortPlayer
          item={item}
          isActive={isActive}
          isFocused={isFocused}
          muted={muted}
          onToggleMuted={onToggleMuted}
          onReportProgress={onReportProgress}
          onEnded={onEnded}
        />
      ) : (
        <PosterBackground item={item} />
      )}
      {!item.available ? (
        <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center" pointerEvents="none">
          <Text className="rounded-md bg-neutral-950/80 px-3 py-1.5 text-sm font-semibold text-white">
            No disponible
          </Text>
        </View>
      ) : null}
      <View pointerEvents="none" className="absolute bottom-0 left-0 right-0 px-4 pb-7">
        <Text
          numberOfLines={2}
          className="text-lg font-bold text-white"
          style={{
            textShadowColor: "rgba(0, 0, 0, 0.65)",
            textShadowOffset: { width: 0, height: 1 },
            textShadowRadius: 3,
          }}
        >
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
    </View>
  );
}
