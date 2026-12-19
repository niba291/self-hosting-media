import { useCallback, useEffect, useRef, useState } from "react";
import type {
  SeekSide,
  TapZone,
  UseControlsVisibilityResult,
  UseScrubChangeResult,
  UseSeekFeedbackResult,
  UseTapControlsOptions,
  UseTapControlsResult,
} from "@/interfaces";

const CONTROLS_HIDE_DELAY_MS = 3500;
const DOUBLE_TAP_DELAY_MS = 280;
const SEEK_FEEDBACK_DURATION_MS = 700;
const SIDE_ZONE_RATIO = 0.35;

export function useControlsVisibility(isPlaying: boolean): UseControlsVisibilityResult {
  const [controlsVisible, setControlsVisible] = useState(true);
  const hideTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const clearControlsTimer = useCallback(() => {
    if (hideTimerRef.current !== null) {
      clearTimeout(hideTimerRef.current);
      hideTimerRef.current = null;
    }
  }, []);

  const scheduleHideControls = useCallback(() => {
    clearControlsTimer();
    hideTimerRef.current = setTimeout(() => {
      hideTimerRef.current = null;
      setControlsVisible(false);
    }, CONTROLS_HIDE_DELAY_MS);
  }, [clearControlsTimer]);

  const showControls = useCallback(() => {
    setControlsVisible(true);
    clearControlsTimer();
    if (isPlaying) {
      scheduleHideControls();
    }
  }, [clearControlsTimer, isPlaying, scheduleHideControls]);

  const hideControls = useCallback(() => {
    clearControlsTimer();
    setControlsVisible(false);
  }, [clearControlsTimer]);

  const toggleControls = useCallback(() => {
    if (controlsVisible) {
      hideControls();
      return;
    }
    showControls();
  }, [controlsVisible, hideControls, showControls]);

  useEffect(() => clearControlsTimer, [clearControlsTimer]);

  return {
    controlsVisible,
    setControlsVisible,
    clearControlsTimer,
    scheduleHideControls,
    showControls,
    hideControls,
    toggleControls,
  };
}

export function useSeekFeedback(): UseSeekFeedbackResult {
  const [seekFeedback, setSeekFeedback] = useState<UseSeekFeedbackResult["seekFeedback"]>(null);
  const feedbackTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const flashSeek = useCallback((side: SeekSide) => {
    setSeekFeedback({ side, key: Date.now() });
    if (feedbackTimerRef.current !== null) {
      clearTimeout(feedbackTimerRef.current);
    }
    feedbackTimerRef.current = setTimeout(() => {
      feedbackTimerRef.current = null;
      setSeekFeedback(null);
    }, SEEK_FEEDBACK_DURATION_MS);
  }, []);

  useEffect(
    () => () => {
      if (feedbackTimerRef.current !== null) {
        clearTimeout(feedbackTimerRef.current);
        feedbackTimerRef.current = null;
      }
    },
    [],
  );

  return { seekFeedback, flashSeek };
}

export function useTapControls({
  width,
  onSeek,
  onTogglePlayback,
  onToggleControls,
}: UseTapControlsOptions): UseTapControlsResult {
  const tapTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const pendingTapZoneRef = useRef<TapZone | null>(null);

  useEffect(
    () => () => {
      if (tapTimerRef.current !== null) {
        clearTimeout(tapTimerRef.current);
        tapTimerRef.current = null;
      }
      pendingTapZoneRef.current = null;
    },
    [],
  );

  const resolveZone = useCallback(
    (locationX: number): TapZone => {
      const ratio = width > 0 ? locationX / width : 0.5;
      if (ratio < SIDE_ZONE_RATIO) {
        return "left";
      }
      if (ratio > 1 - SIDE_ZONE_RATIO) {
        return "right";
      }
      return "center";
    },
    [width],
  );

  const handleSurfacePress = useCallback(
    (event: Parameters<UseTapControlsResult["handleSurfacePress"]>[0]) => {
      const zone = resolveZone(event.nativeEvent.locationX);
      if (tapTimerRef.current !== null) {
        clearTimeout(tapTimerRef.current);
        tapTimerRef.current = null;
        const pendingZone = pendingTapZoneRef.current;
        pendingTapZoneRef.current = null;
        if (zone !== "center" && zone === pendingZone) {
          onSeek(zone);
          return;
        }
        if (zone === "center" && pendingZone === "center") {
          onTogglePlayback();
          return;
        }
        onToggleControls();
        return;
      }
      pendingTapZoneRef.current = zone;
      tapTimerRef.current = setTimeout(() => {
        tapTimerRef.current = null;
        pendingTapZoneRef.current = null;
        onToggleControls();
      }, DOUBLE_TAP_DELAY_MS);
    },
    [resolveZone, onToggleControls, onTogglePlayback, onSeek],
  );

  return { handleSurfacePress };
}

export function useScrubChange(
  onScrubChange?: (scrubbing: boolean) => void,
): UseScrubChangeResult {
  const isScrubbingRef = useRef(false);
  const onScrubChangeRef = useRef(onScrubChange);

  useEffect(() => {
    onScrubChangeRef.current = onScrubChange;
  });

  const setScrubbing = useCallback((scrubbing: boolean) => {
    isScrubbingRef.current = scrubbing;
    onScrubChangeRef.current?.(scrubbing);
  }, []);

  useEffect(
    () => () => {
      if (isScrubbingRef.current) {
        isScrubbingRef.current = false;
        onScrubChangeRef.current?.(false);
      }
    },
    [],
  );

  return { isScrubbingRef, setScrubbing };
}
