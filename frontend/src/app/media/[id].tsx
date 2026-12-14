import { Image } from "expo-image";
import { router, useLocalSearchParams } from "expo-router";
import { openBrowserAsync } from "expo-web-browser";
import { useEffect, useState } from "react";
import { Pressable, ScrollView, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { MediaPlayer } from "@/components/player/media-player";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { EmptyState } from "@/components/ui/empty-state";
import { Loading } from "@/components/ui/loading";
import { useMediaDetail } from "@/hooks/use-media";
import { usePatchWatchState } from "@/hooks/use-watch-state";
import {
  mediaBannerUrl,
  mediaThumbnailUrl,
  type MediaKind,
  type MediaSummary,
  type WatchStatePatch,
  type WatchStatus,
} from "@/utils/api";
import { formatDuration, formatYear } from "@/utils/format";

const KIND_LABELS: Record<MediaKind, string> = {
  movie: "Película",
  series: "Serie",
  anime: "Anime",
  short: "Short",
};

const STATUS_LABELS: Record<WatchStatus, string> = {
  none: "Sin ver",
  watching: "Viendo",
  watched: "Visto",
  dropped: "Abandonado",
};

function parseMediaId(raw: string | string[] | undefined): number | null {
  const value = Array.isArray(raw) ? raw[0] : raw;
  if (value === undefined || !/^[0-9]+$/.test(value.trim())) {
    return null;
  }
  const parsed = Number(value.trim());
  if (!Number.isSafeInteger(parsed) || parsed <= 0) {
    return null;
  }
  return parsed;
}

function initialOf(title: string): string {
  const trimmed = title.trim();
  return trimmed.length > 0 ? trimmed.charAt(0).toUpperCase() : "?";
}

function Badge({ label }: { label: string }) {
  return (
    <View className="rounded-md bg-neutral-200 px-2 py-0.5 dark:bg-neutral-800">
      <Text className="text-xs font-semibold text-neutral-700 dark:text-neutral-200">{label}</Text>
    </View>
  );
}

interface DetailBannerProps {
  mediaId: number;
  bannerId: number | null;
  title: string;
}

function DetailBanner({ mediaId, bannerId, title }: DetailBannerProps) {
  const [stage, setStage] = useState<"banner" | "thumbnail" | "none">(
    bannerId !== null ? "banner" : "none",
  );

  useEffect(() => {
    setStage(bannerId !== null ? "banner" : "none");
  }, [bannerId, mediaId]);

  if (bannerId === null || stage === "none") {
    return (
      <View className="aspect-video w-full items-center justify-center gap-1 overflow-hidden rounded-xl bg-neutral-200 px-6 dark:bg-neutral-800">
        <Text className="text-4xl font-bold text-neutral-500 dark:text-neutral-400">{initialOf(title)}</Text>
        <Text numberOfLines={1} className="text-sm font-medium text-neutral-500 dark:text-neutral-400">
          {title}
        </Text>
      </View>
    );
  }

  return (
    <View className="aspect-video w-full overflow-hidden rounded-xl bg-neutral-200 dark:bg-neutral-800">
      <Image
        source={{ uri: stage === "banner" ? mediaBannerUrl(bannerId) : mediaThumbnailUrl(bannerId) }}
        style={{ width: "100%", height: "100%" }}
        contentFit="cover"
        transition={200}
        recyclingKey={`${mediaId}-${bannerId}-${stage}`}
        accessibilityLabel={title}
        onError={() => setStage(stage === "banner" ? "thumbnail" : "none")}
      />
    </View>
  );
}

interface EpisodeRowProps {
  episode: MediaSummary;
  onPress: () => void;
}

function EpisodeRow({ episode, onPress }: EpisodeRowProps) {
  const [imageFailed, setImageFailed] = useState(false);
  const progress = Math.min(100, Math.max(0, episode.progressPct));
  const numberLabel = episode.episodeNumber !== null ? `E${episode.episodeNumber}` : "Episodio";

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${numberLabel}: ${episode.title}`}
      onPress={onPress}
      className="flex-row items-center gap-3 rounded-xl border border-neutral-200 bg-white p-2 active:opacity-80 dark:border-neutral-800 dark:bg-neutral-900"
    >
      <View className="aspect-video w-28 shrink-0 overflow-hidden rounded-lg bg-neutral-200 dark:bg-neutral-800">
        {!imageFailed ? (
          <Image
            source={{ uri: mediaThumbnailUrl(episode.id) }}
            style={{ width: "100%", height: "100%" }}
            contentFit="cover"
            transition={200}
            recyclingKey={String(episode.id)}
            onError={() => setImageFailed(true)}
            accessibilityLabel={episode.title}
          />
        ) : (
          <View className="h-full w-full items-center justify-center">
            <Text className="text-lg font-bold text-neutral-500 dark:text-neutral-400">
              {episode.episodeNumber !== null ? String(episode.episodeNumber) : initialOf(episode.title)}
            </Text>
          </View>
        )}
      </View>
      <View className="flex-1 gap-1">
        <View className="flex-row flex-wrap items-center gap-1.5">
          <Text className="text-xs font-semibold text-neutral-500 dark:text-neutral-400">{numberLabel}</Text>
          {episode.watchStatus !== "none" ? (
            <Text className="text-xs font-medium text-blue-600 dark:text-blue-400">
              {STATUS_LABELS[episode.watchStatus]}
            </Text>
          ) : null}
          {!episode.available ? (
            <Text className="text-xs font-medium text-red-600 dark:text-red-400">No disponible</Text>
          ) : null}
        </View>
        <Text numberOfLines={2} className="text-sm font-semibold text-neutral-900 dark:text-neutral-100">
          {episode.title}
        </Text>
        <View className="flex-row flex-wrap items-center gap-2">
          {episode.durationSecs !== null ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">
              {formatDuration(episode.durationSecs)}
            </Text>
          ) : null}
          {progress > 0 ? (
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">{`${Math.round(progress)}% visto`}</Text>
          ) : null}
        </View>
        {progress > 0 ? (
          <View className="h-1 overflow-hidden rounded-full bg-neutral-200 dark:bg-neutral-800">
            <View className="h-1 bg-blue-500" style={{ width: `${progress}%` }} />
          </View>
        ) : null}
      </View>
      <Text className="text-xl text-neutral-400 dark:text-neutral-500">›</Text>
    </Pressable>
  );
}

export default function MediaDetailScreen() {
  const params = useLocalSearchParams<{ id: string | string[] }>();
  const numericId = parseMediaId(params.id);
  const detailQuery = useMediaDetail(numericId);
  const patchMutation = usePatchWatchState(numericId ?? 0);

  const [playerStarted, setPlayerStarted] = useState(false);
  const [pendingAction, setPendingAction] = useState<string | null>(null);
  const [nsfwWarningVisible, setNsfwWarningVisible] = useState(false);
  const [externalError, setExternalError] = useState<string | null>(null);

  useEffect(() => {
    setPlayerStarted(false);
    setPendingAction(null);
    setNsfwWarningVisible(false);
    setExternalError(null);
  }, [numericId]);

  const goBack = () => {
    if (router.canGoBack()) {
      router.back();
      return;
    }
    router.replace("/");
  };

  const header = (
    <Button variant="secondary" size="sm" className="self-start" onPress={goBack}>
      Volver
    </Button>
  );

  if (numericId === null) {
    return (
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
        <View className="flex-1 gap-4 p-4">
          {header}
          <EmptyState
            title="Enlace no válido"
            description="El identificador de este contenido no es válido."
          />
        </View>
      </SafeAreaView>
    );
  }

  if (detailQuery.isPending) {
    return (
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
        <View className="flex-1 gap-4 p-4">
          {header}
          <View className="aspect-video w-full rounded-xl bg-neutral-200 dark:bg-neutral-800" />
          <Loading message="Cargando detalle…" />
        </View>
      </SafeAreaView>
    );
  }

  if (detailQuery.isError || !detailQuery.data) {
    const message =
      detailQuery.error instanceof Error
        ? detailQuery.error.message
        : "Revisá que el backend esté disponible e intentá de nuevo.";
    return (
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
        <View className="flex-1 gap-4 p-4">
          {header}
          <EmptyState
            title="No se pudo cargar el detalle"
            description={message}
            action={
              <View className="flex-row gap-2">
                <Button
                  onPress={() => {
                    void detailQuery.refetch();
                  }}
                  loading={detailQuery.isFetching}
                  disabled={detailQuery.isFetching}
                >
                  Reintentar
                </Button>
                <Button variant="secondary" onPress={goBack}>
                  Volver
                </Button>
              </View>
            }
          />
        </View>
      </SafeAreaView>
    );
  }

  const detail = detailQuery.data;
  const status = detail.watchState.status;
  const favorite = detail.watchState.favorite;
  const progress = Math.min(100, Math.max(0, detail.progressPct));
  const firstAvailableEpisode = detail.episodes.find((episode) => episode.available) ?? null;
  const bannerId = detail.isContainer ? firstAvailableEpisode?.id ?? null : detail.id;
  const knownDuration = detail.durationSecs ?? detail.watchState.durationSecs;
  const canResume =
    !detail.isContainer &&
    status !== "watched" &&
    detail.watchState.positionSecs > 0 &&
    knownDuration !== null &&
    detail.watchState.positionSecs < knownDuration * 0.95;
  const verLabel = status === "watched" ? "Ver de nuevo" : canResume ? "Continuar viendo" : "Ver";

  const handlePatch = (action: string, body: WatchStatePatch) => {
    setPendingAction(action);
    patchMutation.mutate(body, {
      onSettled: () => setPendingAction(null),
    });
  };

  const handleOpenRating = () => {
    const url = detail.ratingUrl;
    if (!url) {
      return;
    }
    if (detail.nsfw && !nsfwWarningVisible) {
      setNsfwWarningVisible(true);
      return;
    }
    setExternalError(null);
    void openBrowserAsync(url).catch(() => {
      setExternalError("No se pudo abrir el enlace externo.");
    });
  };

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
      <ScrollView
        className="flex-1"
        contentContainerStyle={{ padding: 16, paddingBottom: 32, gap: 16 }}
        showsVerticalScrollIndicator={false}
      >
        {header}

        <DetailBanner mediaId={detail.id} bannerId={bannerId} title={detail.title} />

        <View className="gap-2">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{detail.title}</Text>
          {detail.episodeNumber !== null && detail.parentId !== null ? (
            <Text className="text-sm text-neutral-500 dark:text-neutral-400">
              {`Episodio ${detail.episodeNumber}`}
            </Text>
          ) : null}
          <View className="flex-row flex-wrap gap-1.5">
            <Badge label={KIND_LABELS[detail.kind]} />
            {detail.year !== null ? <Badge label={formatYear(detail.year)} /> : null}
            {!detail.isContainer && detail.durationSecs !== null ? (
              <Badge label={formatDuration(detail.durationSecs)} />
            ) : null}
            {detail.isContainer ? (
              <Badge
                label={`${detail.episodes.length} ${detail.episodes.length === 1 ? "episodio" : "episodios"}`}
              />
            ) : null}
            <Badge label={STATUS_LABELS[status]} />
            {favorite ? <Badge label="Favorito" /> : null}
            {detail.nsfw ? <Badge label="NSFW" /> : null}
            {!detail.available ? <Badge label="No disponible" /> : null}
          </View>
          {progress > 0 ? (
            <View className="gap-1">
              <View className="h-1.5 overflow-hidden rounded-full bg-neutral-200 dark:bg-neutral-800">
                <View className="h-1.5 bg-blue-500" style={{ width: `${progress}%` }} />
              </View>
              <Text className="text-xs text-neutral-500 dark:text-neutral-400">{`${Math.round(progress)}% visto`}</Text>
            </View>
          ) : null}
        </View>

        {!detail.isContainer ? (
          detail.available ? (
            playerStarted ? (
              <MediaPlayer
                key={detail.id}
                id={detail.id}
                watchState={detail.watchState}
                knownDurationSecs={detail.durationSecs}
                title={detail.title}
                autoPlay
              />
            ) : (
              <View className="gap-1.5">
                <Button onPress={() => setPlayerStarted(true)}>{verLabel}</Button>
                {canResume && knownDuration !== null ? (
                  <Text className="text-center text-xs text-neutral-500 dark:text-neutral-400">
                    {`Vas en ${formatDuration(detail.watchState.positionSecs)} de ${formatDuration(knownDuration)}`}
                  </Text>
                ) : null}
              </View>
            )
          ) : (
            <Card className="gap-1">
              <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">No disponible</Text>
              <Text className="text-sm text-neutral-600 dark:text-neutral-400">
                Este contenido ya no está disponible en el servidor.
              </Text>
            </Card>
          )
        ) : null}

        <View className="gap-1">
          <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
            Sinopsis
          </Text>
          <Text className="text-sm leading-5 text-neutral-700 dark:text-neutral-200">
            {detail.description ?? "Sin descripción."}
          </Text>
        </View>

        {detail.tags.length > 0 ? (
          <View className="gap-2">
            <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
              Etiquetas
            </Text>
            <View className="flex-row flex-wrap gap-1.5">
              {detail.tags.map((tag) => (
                <View
                  key={tag}
                  className="rounded-full border border-neutral-300 px-3 py-1.5 dark:border-neutral-700"
                >
                  <Text className="text-sm font-medium text-neutral-700 dark:text-neutral-300">{tag}</Text>
                </View>
              ))}
            </View>
          </View>
        ) : null}

        <View className="gap-2">
          <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
            Tu estado
          </Text>
          <View className="flex-row flex-wrap gap-2">
            <Button
              size="sm"
              variant={status === "watched" ? "secondary" : "primary"}
              disabled={patchMutation.isPending}
              loading={pendingAction === "watch-status"}
              onPress={() =>
                handlePatch("watch-status", { status: status === "watched" ? "none" : "watched" })
              }
            >
              {status === "watched" ? "Quitar visto" : "Marcar visto"}
            </Button>
            <Button
              size="sm"
              variant={favorite ? "primary" : "secondary"}
              disabled={patchMutation.isPending}
              loading={pendingAction === "favorite"}
              onPress={() => handlePatch("favorite", { favorite: !favorite })}
            >
              {favorite ? "♥ Quitar favorito" : "♡ Favorito"}
            </Button>
            <Button
              size="sm"
              variant={status === "dropped" ? "secondary" : "ghost"}
              disabled={patchMutation.isPending}
              loading={pendingAction === "dropped"}
              onPress={() =>
                handlePatch("dropped", { status: status === "dropped" ? "none" : "dropped" })
              }
            >
              {status === "dropped" ? "Quitar abandonado" : "Abandonado"}
            </Button>
          </View>
          {patchMutation.isError ? (
            <Text className="text-xs text-red-600 dark:text-red-400">
              No se pudo guardar el cambio. Intentá de nuevo.
            </Text>
          ) : null}
        </View>

        {detail.ratingUrl ? (
          <View className="gap-2">
            {nsfwWarningVisible ? (
              <Card>
                <Text className="text-sm text-neutral-700 dark:text-neutral-200">
                  Contenido para adultos — se abrirá el enlace externo.
                </Text>
              </Card>
            ) : null}
            <View className="flex-row flex-wrap gap-2">
              <Button variant="secondary" size="sm" onPress={handleOpenRating}>
                {nsfwWarningVisible ? "Abrir enlace externo" : "Ver calificación externa"}
              </Button>
              {nsfwWarningVisible ? (
                <Button variant="ghost" size="sm" onPress={() => setNsfwWarningVisible(false)}>
                  Cancelar
                </Button>
              ) : null}
            </View>
            {externalError ? (
              <Text className="text-xs text-red-600 dark:text-red-400">{externalError}</Text>
            ) : null}
          </View>
        ) : null}

        {detail.isContainer ? (
          <View className="gap-2">
            <Text className="text-lg font-bold text-neutral-900 dark:text-neutral-50">Episodios</Text>
            {detail.episodes.length === 0 ? (
              <EmptyState
                title="Sin episodios"
                description="Este contenido todavía no tiene episodios disponibles."
              />
            ) : (
              detail.episodes.map((episode) => (
                <EpisodeRow
                  key={episode.id}
                  episode={episode}
                  onPress={() => {
                    router.push({ pathname: "/media/[id]", params: { id: String(episode.id) } });
                  }}
                />
              ))
            )}
          </View>
        ) : null}
      </ScrollView>
    </SafeAreaView>
  );
}
