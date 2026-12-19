import { Redirect, Stack, router, useLocalSearchParams, useIsFocused } from "expo-router";
import { StatusBar } from "expo-status-bar";
import { useCallback, useEffect, useRef, useState } from "react";
import * as ScreenOrientation from "expo-screen-orientation";
import { Platform, View, useWindowDimensions, type LayoutChangeEvent } from "react-native";
import type { PlayerSequenceHandle } from "@/components/player/player-sequence-types";
import { PlayerPage } from "@/components/player/player-page";
import { PlayerStatusScreen } from "@/components/player/player-status-screen";
import { PlayerSequence } from "@/components/player/player-sequence";
import { Button } from "@/components/ui/button";
import { TEXTS } from "@/config/texts";
import { usePlayerSequence } from "@/hooks/use-player-sequence";
import { errorMessage } from "@/utils/errors";
import { containerHref } from "@/utils/media";
import { parsePlayerParams } from "@/utils/player";

interface PlayerContentProps {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
}

function PlayerContent({ numericId, source, tag, q }: PlayerContentProps) {
  const isFocused = useIsFocused();
  const { width: windowWidth, height: windowHeight } = useWindowDimensions();
  const [viewport, setViewport] = useState({ width: windowWidth, height: windowHeight });
  const { detailQuery, detail, parentQuery, sequence, initialIndex } = usePlayerSequence({
    numericId,
    source,
    tag,
    q,
  });

  const [scrolledIndex, setScrolledIndex] = useState<number | null>(null);
  const [isScrubbing, setIsScrubbing] = useState(false);
  const sequenceRef = useRef<PlayerSequenceHandle>(null);
  const viewportWidth = viewport.width;
  const viewportHeight = viewport.height;
  const isLandscape = viewportWidth > viewportHeight;
  const activeIndex = scrolledIndex ?? initialIndex;

  const handleManualRotate = useCallback(() => {
    if (Platform.OS === "web") {
      return;
    }
    void ScreenOrientation.lockAsync(
      !isLandscape
        ? ScreenOrientation.OrientationLock.LANDSCAPE
        : ScreenOrientation.OrientationLock.PORTRAIT_UP,
    ).catch(() => undefined);
  }, [isLandscape]);

  const goBack = () => {
    if (router.canGoBack()) {
      router.back();
      return;
    }
    router.replace("/");
  };

  if (numericId === null) {
    return (
      <PlayerStatusScreen
        title={TEXTS.detail.invalidLinkTitle}
        description={TEXTS.detail.invalidLinkDescription}
        onClose={goBack}
      />
    );
  }

  if (detailQuery.isError) {
    return (
      <PlayerStatusScreen
        title={TEXTS.detail.loadErrorTitle}
        description={errorMessage(detailQuery.error, TEXTS.common.backendUnavailable)}
        onClose={goBack}
        action={
          <View className="flex-row gap-2">
            <Button
              onPress={() => {
                void detailQuery.refetch();
              }}
              loading={detailQuery.isFetching}
              disabled={detailQuery.isFetching}
            >
              {TEXTS.common.retry}
            </Button>
            <Button variant="secondary" onPress={goBack}>
              {TEXTS.common.back}
            </Button>
          </View>
        }
      />
    );
  }

  if (
    !detail ||
    sequence.length === 0 ||
    (detail.parentId !== null && parentQuery.isLoading && !parentQuery.data)
  ) {
    return <PlayerStatusScreen title={TEXTS.player.loadingVideo} loading onClose={goBack} />;
  }

  if (detail.isContainer) {
    return <Redirect href={containerHref(detail.id)} />;
  }

  if (!detail.available) {
    return (
      <PlayerStatusScreen
        title={TEXTS.common.unavailable}
        description={`${detail.title}. ${TEXTS.detail.unavailableDescription}`}
        onClose={goBack}
      />
    );
  }

  const goToIndex = (index: number) => {
    if (sequence.length === 0) {
      return;
    }
    const safe = (index + sequence.length) % sequence.length;
    setScrolledIndex((prev) => (prev === safe ? prev : safe));
    sequenceRef.current?.setPage(safe, Math.abs(safe - activeIndex) <= 1);
  };

  const handleEnded = (index: number) => {
    if (sequence.length <= 1) {
      return false;
    }
    goToIndex(index + 1);
    return true;
  };

  const handleIndexChange = (index: number) => {
    const safe = Math.min(Math.max(index, 0), sequence.length - 1);
    setScrolledIndex((prev) => (prev === safe ? prev : safe));
  };

  const handleLayout = (event: LayoutChangeEvent) => {
    const { width, height } = event.nativeEvent.layout;
    if (width <= 0 || height <= 0) {
      return;
    }
    setViewport((prev) =>
      Math.abs(prev.width - width) <= 1 && Math.abs(prev.height - height) <= 1
        ? prev
        : { width, height },
    );
  };

  return (
    <View className="flex-1 bg-black" onLayout={handleLayout}>
      <StatusBar hidden />
      <PlayerSequence
        ref={sequenceRef}
        items={sequence}
        initialIndex={initialIndex}
        scrollEnabled={!isScrubbing}
        onIndexChange={handleIndexChange}
        renderPage={(index) => {
          const item = sequence[index];
          if (!item) {
            return null;
          }
          return (
            <PlayerPage
              key={item.id}
              item={item}
              isActive={index === activeIndex}
              showPoster={Math.abs(index - activeIndex) <= 1}
              isFocused={isFocused}
              isLandscape={isLandscape}
              viewportWidth={viewportWidth}
              viewportHeight={viewportHeight}
              sequenceLength={sequence.length}
              onEnded={() => handleEnded(index)}
              onPrev={() => goToIndex(index - 1)}
              onNext={() => goToIndex(index + 1)}
              onClose={goBack}
              onScrubChange={setIsScrubbing}
              onRotate={handleManualRotate}
            />
          );
        }}
      />
    </View>
  );
}

export default function PlayerScreen() {
  const params = useLocalSearchParams<{
    id: string | string[];
    source?: string | string[];
    tag?: string | string[];
    q?: string | string[];
  }>();
  const { numericId, source, tag, q } = parsePlayerParams(params);

  useEffect(() => {
    return () => {
      if (Platform.OS === "web") {
        return;
      }
      void ScreenOrientation.lockAsync(ScreenOrientation.OrientationLock.PORTRAIT_UP).catch(
        () => undefined,
      );
    };
  }, []);

  return (
    <>
      <Stack.Screen options={{ animation: "fade" }} />
      <PlayerContent
        key={numericId ?? "invalid"}
        numericId={numericId}
        source={source}
        tag={tag}
        q={q}
      />
    </>
  );
}
