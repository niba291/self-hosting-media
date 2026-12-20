import { StatusBar } from "expo-status-bar";
import { VideoView } from "expo-video";
import { useRef } from "react";
import { Platform, Pressable, useWindowDimensions, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { PlayerBottomBar } from "@/components/player/player-bottom-bar";
import { PlayerCenterButton, SeekFeedback } from "@/components/player/player-controls";
import { PlayerErrorOverlay, PlayerPosterOverlay } from "@/components/player/player-overlays";
import { PlayerTopBar } from "@/components/player/player-top-bar";
import { TEXTS } from "@/config/texts";
import { useMediaPlayer } from "@/hooks/use-media-player";
import type { MediaPlayerProps } from "@/interfaces";

export function MediaPlayer({
  id,
  watchState,
  knownDurationSecs,
  title,
  autoPlay = false,
  muted = false,
  isLandscape = false,
  viewportWidth,
  viewportHeight,
  onRotate,
  onClose,
  overlay,
  onEnded,
  onScrubChange,
}: MediaPlayerProps) {
  const insets = useSafeAreaInsets();
  const { height: windowHeight, width: windowWidth } = useWindowDimensions();
  const playerWidth = viewportWidth ?? windowWidth;
  const playerHeight = viewportHeight ?? windowHeight;
  const isDesktop = Platform.OS === "web";
  const bottomScrimHeight = Math.min(420, Math.max(220, playerHeight * 0.5));
  const topScrimHeight = insets.top + 76;
  const videoViewRef = useRef<VideoView>(null);

  const {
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
    showControls,
    togglePlayback,
    seekBy,
    handleSurfacePress,
    seekToFraction,
    handleScrubStart,
    handleScrubEnd,
    handleRetry,
  } = useMediaPlayer({
    id,
    watchState,
    knownDurationSecs,
    autoPlay,
    muted,
    playerWidth,
    onEnded,
    onScrubChange,
  });

  const handleRotatePress = () => {
    onRotate?.();
    showControls();
  };

  const handleFullscreenPress = () => {
    showControls();
    void videoViewRef.current?.enterFullscreen().catch(() => undefined);
  };

  const showPoster = !firstFrameRendered && playerStatus !== "error";
  const showLoading = (playerStatus === "idle" || playerStatus === "loading") && !playerError;
  const playedPct =
    durationSecs > 0 ? Math.min(100, Math.max(0, (currentTime / durationSecs) * 100)) : 0;

  return (
    <View className="flex-1 bg-black">
      <StatusBar hidden />
      <VideoView
        ref={videoViewRef}
        player={player}
        style={{ width: "100%", height: "100%" }}
        nativeControls={false}
        contentFit="contain"
        surfaceType="textureView"
        playsInline
        onFirstFrameRender={handleFirstFrameRendered}
      />
      {showPoster ? (
        <PlayerPosterOverlay id={id} title={title} showLoading={showLoading} />
      ) : null}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.showControls}
        onPress={handleSurfacePress}
        className="absolute bottom-0 left-0 right-0 top-0"
      />
      {seekFeedback ? <SeekFeedback key={seekFeedback.key} side={seekFeedback.side} /> : null}
      {controlsVisible ? (
        <View pointerEvents="box-none" className="absolute bottom-0 left-0 right-0 top-0">
          <PlayerTopBar
            title={title}
            isLandscape={isLandscape}
            isDesktop={isDesktop}
            topInset={insets.top}
            leftInset={insets.left}
            rightInset={insets.right}
            scrimHeight={topScrimHeight}
            playerWidth={playerWidth}
            onClose={onClose}
            onRotatePress={handleRotatePress}
            onFullscreenPress={handleFullscreenPress}
          />
          <PlayerCenterButton
            isPlaying={isPlaying}
            accessibilityLabel={isPlaying ? TEXTS.player.pause : TEXTS.player.play}
            onPress={togglePlayback}
          />
          <PlayerBottomBar
            overlay={overlay}
            width={playerWidth}
            scrimHeight={bottomScrimHeight}
            paddingBottom={insets.bottom + 10}
            paddingLeft={Math.max(16, insets.left)}
            paddingRight={Math.max(16, insets.right)}
            progressPct={playedPct}
            currentTime={currentTime}
            durationSecs={durationSecs}
            accessibilityLabel={TEXTS.player.seekBar}
            onShowControls={showControls}
            onScrubStart={handleScrubStart}
            onScrubMove={seekToFraction}
            onScrubEnd={handleScrubEnd}
            onSeekBy={(delta) => seekBy(delta, delta < 0 ? "left" : "right")}
          />
        </View>
      ) : null}
      {playerError ? (
        <PlayerErrorOverlay
          playerError={playerError}
          isRetrying={isRetrying}
          onRetry={() => void handleRetry()}
          onClose={onClose}
        />
      ) : null}
    </View>
  );
}
