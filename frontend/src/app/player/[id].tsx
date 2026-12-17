import { Redirect, Stack, router, useLocalSearchParams } from "expo-router";
import { StatusBar } from "expo-status-bar";
import { useState, type ReactNode } from "react";
import { ActivityIndicator, Pressable, Text, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { MediaPlayer } from "@/components/player/media-player";
import { Badge } from "@/components/ui/badge";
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
        className="absolute left-4 h-10 w-10 items-center justify-center rounded-full border border-white/30 bg-neutral-950/60 active:opacity-80"
        style={{ top: insets.top + 12 }}
      >
        <Icon name="x" size={20} color="#ffffff" />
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
  const progress = Math.min(100, Math.max(0, detail.progressPct));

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
          <View className="gap-3">
            <View className="gap-1">
              <Text numberOfLines={2} className="text-base font-bold text-neutral-900 dark:text-neutral-50">
                {detail.title}
              </Text>
              <View className="flex-row flex-wrap items-center gap-1.5">
                {detail.year !== null ? <Badge label={formatYear(detail.year)} /> : null}
                {detail.durationSecs !== null ? <Badge label={formatDuration(detail.durationSecs)} /> : null}
                {status !== "none" ? <Badge label={TEXTS.watchStatus[status]} /> : null}
              </View>
              {progress > 0 ? (
                <View className="mt-1 h-1 overflow-hidden rounded-full bg-neutral-200 dark:bg-neutral-800">
                  <View className="h-1 bg-blue-500" style={{ width: `${progress}%` }} />
                </View>
              ) : null}
            </View>
            <MediaActionButtons
              status={status}
              favorite={favorite}
              pendingAction={pendingAction}
              disabled={patchMutation.isPending}
              layout="horizontal"
              showLabels
              onPatch={handlePatch}
            />
            {patchMutation.isError ? (
              <Text className="text-xs text-red-600 dark:text-red-400">{TEXTS.detail.saveError}</Text>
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
