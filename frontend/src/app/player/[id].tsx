import { Redirect, Stack, router, useLocalSearchParams, useIsFocused } from "expo-router";
import { StatusBar } from "expo-status-bar";
import { useRef, useState } from "react";
import { View } from "react-native";
import { PlayerPage } from "@/components/player/player-page";
import {
  PlayerInvalidLinkScreen,
  PlayerLoadErrorScreen,
  PlayerLoadingScreen,
  PlayerUnavailableScreen,
} from "@/components/player/player-status-screens";
import { PlayerSequence } from "@/components/player/player-sequence";
import { usePlayerSequence } from "@/hooks/use-player-sequence";
import { usePlayerViewport } from "@/hooks/use-player-viewport";
import type { PlayerContentProps, PlayerSequenceHandle } from "@/interfaces";
import { containerHref } from "@/utils/media";
import { parsePlayerParams } from "@/utils/player";

function goBack() {
  if (router.canGoBack()) {
    router.back();
    return;
  }
  router.replace("/");
}

function PlayerContent({ numericId, source, tag, q }: PlayerContentProps) {
  const isFocused = useIsFocused();
  const { viewportWidth, viewportHeight, isLandscape, handleLayout, handleManualRotate } =
    usePlayerViewport();
  const { detailQuery, detail, parentQuery, sequence, initialIndex } = usePlayerSequence({
    numericId,
    source,
    tag,
    q,
  });

  const [scrolledIndex, setScrolledIndex] = useState<number | null>(null);
  const [isScrubbing, setIsScrubbing] = useState(false);
  const sequenceRef = useRef<PlayerSequenceHandle>(null);
  const activeIndex = scrolledIndex ?? initialIndex;

  if (numericId === null) {
    return <PlayerInvalidLinkScreen onClose={goBack} />;
  }

  if (detailQuery.isError) {
    return (
      <PlayerLoadErrorScreen
        error={detailQuery.error}
        isFetching={detailQuery.isFetching}
        onRetry={() => {
          void detailQuery.refetch();
        }}
        onClose={goBack}
      />
    );
  }

  if (
    !detail ||
    sequence.length === 0 ||
    (detail.parentId !== null && parentQuery.isLoading && !parentQuery.data)
  ) {
    return <PlayerLoadingScreen onClose={goBack} />;
  }

  if (detail.isContainer) {
    return <Redirect href={containerHref(detail.id)} />;
  }

  if (!detail.available) {
    return <PlayerUnavailableScreen title={detail.title} onClose={goBack} />;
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
