import { Redirect, Stack, router, useLocalSearchParams } from "expo-router";
import { StatusBar } from "expo-status-bar";
import { useState, type ReactNode } from "react";
import { ActivityIndicator, Pressable, Text, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { MediaPlayer } from "@/components/player/media-player";
import { Button } from "@/components/ui/button";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useLibraryDetail } from "@/hooks/use-media";
import { usePatchWatchState } from "@/hooks/use-watch-state";
import type { WatchStatePatch } from "@/utils/api";
import { errorMessage } from "@/utils/errors";
import { formatDuration, formatYear } from "@/utils/format";
import { containerHref, parseMediaId } from "@/utils/media";

interface PlayerStatusScreenProps {
  title: string;
  description?: string;
  action?: ReactNode;
  loading?: boolean;
  onClose: () => void;
}

function PlayerStatusScreen({ title, description, action, loading = false, onClose }: PlayerStatusScreenProps) {
  const insets = useSafeAreaInsets();

  return (
    <View className="flex-1 items-center justify-center gap-3 bg-black px-6">
      <StatusBar hidden />
      {loading ? <ActivityIndicator size="large" color="#ffffff" /> : null}
      <Text className="text-center text-lg font-semibold text-white">{title}</Text>
      {description ? <Text className="text-center text-sm text-neutral-300">{description}</Text> : null}
      {action ? <View className="mt-2">{action}</View> : null}
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={TEXTS.player.exitFullscreen}
        onPress={onClose}
        className="absolute left-4 h-12 w-12 items-center justify-center rounded-full active:bg-white/15"
        style={{ top: insets.top + 8 }}
      >
        <Icon name="arrow-left" size={26} color="#ffffff" />
      </Pressable>
    </View>
  );
}

interface PlayerContentProps {
  numericId: number | null;
}

function PlayerContent({ numericId }: PlayerContentProps) {
  const detailQuery = useLibraryDetail(numericId);
  const patchMutation = usePatchWatchState(numericId ?? 0);
  const [pendingAction, setPendingAction] = useState<string | null>(null);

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

  if (detailQuery.isPending) {
    return <PlayerStatusScreen title={TEXTS.player.loadingVideo} loading onClose={goBack} />;
  }

  if (detailQuery.isError || !detailQuery.data) {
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

  const detail = detailQuery.data;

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

  const status = detail.watchState.status;
  const favorite = detail.watchState.favorite;
  const metaParts = [
    detail.year !== null ? formatYear(detail.year) : null,
    detail.durationSecs !== null ? formatDuration(detail.durationSecs) : null,
    status !== "none" ? TEXTS.watchStatus[status] : null,
  ].filter((value): value is string => value !== null);

  const handlePatch = (action: string, body: WatchStatePatch) => {
    setPendingAction(action);
    patchMutation.mutate(body, {
      onSettled: () => setPendingAction(null),
    });
  };

  return (
    <View className="flex-1 bg-black">
      <MediaPlayer
        key={detail.id}
        id={detail.id}
        watchState={detail.watchState}
        knownDurationSecs={detail.durationSecs}
        title={detail.title}
        autoPlay
        onClose={goBack}
        overlay={
          <View className="gap-2">
            {metaParts.length > 0 ? (
              <Text
                className="text-xs font-medium text-white/85"
                style={{
                  textShadowColor: "rgba(0,0,0,0.6)",
                  textShadowOffset: { width: 0, height: 1 },
                  textShadowRadius: 4,
                }}
              >
                {metaParts.join(" · ")}
              </Text>
            ) : null}
            <MediaActionButtons
              status={status}
              favorite={favorite}
              pendingAction={pendingAction}
              disabled={patchMutation.isPending}
              layout="horizontal"
              showLabels
              variant="overlay"
              onPatch={handlePatch}
            />
            {patchMutation.isError ? (
              <Text className="text-xs font-medium text-red-300">{TEXTS.detail.saveError}</Text>
            ) : null}
          </View>
        }
      />
    </View>
  );
}

export default function PlayerScreen() {
  const params = useLocalSearchParams<{ id: string | string[] }>();
  const numericId = parseMediaId(params.id);

  return (
    <>
      <Stack.Screen options={{ animation: "fade" }} />
      <PlayerContent key={numericId ?? "invalid"} numericId={numericId} />
    </>
  );
}
