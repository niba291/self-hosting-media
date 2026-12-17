import { useEvent, useEventListener } from "expo";
import { Image } from "expo-image";
import { VideoView, useVideoPlayer } from "expo-video";
import { useCallback, useEffect, useRef, useState } from "react";
import { Dimensions, Pressable, Text, View, type GestureResponderEvent } from "react-native";
import type { ReportShortProgress } from "@/hooks/use-shorts";
import { TEXTS } from "@/config/texts";
import { Icon } from "@/components/ui/icon";
import { absoluteMediaUrl, mediaStreamUrl, mediaThumbnailUrl, type MediaSummary } from "@/utils/api";

export interface ShortItemProps {
  item: MediaSummary;
  height: number;
  isActive: boolean;
  isInWindow: boolean;
  isFocused: boolean;
  onReportProgress: ReportShortProgress;
  onEnded?: () => boolean;
  onScrubChange?: (scrubbing: boolean) => void;
}

interface ShortPlayerProps {
  item: MediaSummary;
  isActive: boolean;
  isFocused: boolean;
  onReportProgress: ReportShortProgress;
  onEnded?: () => boolean;
  onScrubChange?: (scrubbing: boolean) => void;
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
        transition={200}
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
  onReportProgress,
  onEnded,
  onScrubChange,
}: ShortPlayerProps) {
  const shouldPlay = isActive && isFocused;
  const [holdPaused, setHoldPaused] = useState(false);
  const [hasFirstFrame, setHasFirstFrame] = useState(false);
  const [progressPct, setProgressPct] = useState(0);
  const [positionSecs, setPositionSecs] = useState(0);
  const [durationSecs, setDurationSecs] = useState(item.durationSecs ?? 0);
  const positionRef = useRef(0);
  const durationRef = useRef(item.durationSecs ?? 0);
  const lastReportedRef = useRef<{ positionSecs: number; durationSecs: number } | null>(null);
  const endedRef = useRef(false);
  const barWidthRef = useRef(0);
  const holdTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const lastTapRef = useRef<{ time: number; side: "left" | "right" } | null>(null);
  const [seekFlash, setSeekFlash] = useState<{ side: "left" | "right"; text: string; id: number } | null>(null);
  const reportRef = useRef(onReportProgress);
  const onEndedRef = useRef(onEnded);
  const onScrubChangeRef = useRef(onScrubChange);

  const player = useVideoPlayer({ uri: mediaStreamUrl(item.id) }, (instance) => {
    instance.loop = false;
    instance.muted = false;
    instance.bufferOptions = {
      preferredForwardBufferDuration: 30,
      minBufferForPlayback: 5,
      waitsToMinimizeStalling: true,
    };
    instance.timeUpdateEventInterval = 0.25;
    instance.currentTime = 0;
  });

  const { status } = useEvent(player, "statusChange", { status: player.status });

  useEffect(() => {
    reportRef.current = onReportProgress;
    onEndedRef.current = onEnded;
    onScrubChangeRef.current = onScrubChange;
  });

  const setScrubbing = useCallback((scrubbing: boolean) => {
    onScrubChangeRef.current?.(scrubbing);
  }, []);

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
      lastReportedRef.current = null;
      setProgressPct(0);
      setPositionSecs(0);
      player.play();
    }
  });

  useEffect(() => {
    if (shouldPlay && !holdPaused) {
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
    player.pause();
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
      endedRef.current = false;
      positionRef.current = next;
      setPositionSecs(next);
      setProgressPct(fraction * 100);
    },
    [player],
  );

  const handleBarRespond = useCallback(
    (event: GestureResponderEvent) => seekFromLocationX(event.nativeEvent.locationX),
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
        setSeekFlash({
          side,
          text: side === "left" ? TEXTS.shorts.seekBackLabel : TEXTS.shorts.seekForwardLabel,
          id: now,
        });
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
      onScrubChangeRef.current?.(false);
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
        surfaceType="surfaceView"
        playsInline
        onFirstFrameRender={handleFirstFrame}
      />
      {!hasFirstFrame ? <PosterBackground item={item} /> : null}
      {status === "error" ? (
        <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center px-8" pointerEvents="none">
          <Text className="text-center text-sm font-semibold text-white">{TEXTS.shorts.playError}</Text>
        </View>
      ) : null}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.shorts.holdToPauseA11y}
        accessibilityState={{ disabled: !shouldPlay }}
        onPress={handlePress}
        onPressIn={handlePressIn}
        onPressOut={handlePressOut}
        className="absolute bottom-0 left-0 right-0 top-0"
      />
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
        accessibilityLabel={TEXTS.shorts.seekBarA11y}
        accessibilityValue={{
          min: 0,
          max: 100,
          now: Math.round(progressPct),
          text: `${formatClock(positionSecs)} de ${formatClock(durationSecs)}`,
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
        onStartShouldSetResponder={() => true}
        onStartShouldSetResponderCapture={() => true}
        onMoveShouldSetResponder={() => true}
        onResponderGrant={(event) => {
          setScrubbing(true);
          handleBarRespond(event);
        }}
        onResponderMove={handleBarRespond}
        onResponderRelease={() => setScrubbing(false)}
        onResponderTerminate={() => setScrubbing(false)}
        onResponderTerminationRequest={() => false}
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
  onReportProgress,
  onEnded,
  onScrubChange,
}: ShortItemProps) {
  const showPlayer = isInWindow && item.available;
  const badges: string[] = [TEXTS.shorts.title];
  if (item.durationSecs !== null) {
    badges.push(formatClock(item.durationSecs));
  }
  if (item.watchStatus !== "none") {
    badges.push(TEXTS.watchStatus[item.watchStatus]);
  }
  if (item.progressPct > 0) {
    badges.push(TEXTS.common.percentSeen(item.progressPct));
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
          onReportProgress={onReportProgress}
          onEnded={onEnded}
          onScrubChange={onScrubChange}
        />
      ) : (
        <PosterBackground item={item} />
      )}
      {!item.available ? (
        <View className="absolute bottom-0 left-0 right-0 top-0 items-center justify-center" pointerEvents="none">
          <Text className="rounded-md bg-neutral-950/80 px-3 py-1.5 text-sm font-semibold text-white">
            {TEXTS.common.unavailable}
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
