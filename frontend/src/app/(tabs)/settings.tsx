import { useQuery } from "@tanstack/react-query";
import Constants from "expo-constants";
import { ScrollView, Switch, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Loading } from "@/components/ui/loading";
import { API_URL } from "@/config/env";
import { useAppPreferences } from "@/context/app-preferences";
import { useScan } from "@/hooks/use-media";
import { ApiError, getHealth, scanStatus } from "@/utils/api";

function errorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    return error.message;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return "Ocurrió un error inesperado.";
}

function formatDate(value: string | null): string {
  if (value === null) {
    return "—";
  }
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return date.toLocaleString("es-AR");
}

function Row({ label, value }: { label: string; value: string }) {
  return (
    <View className="flex-row items-start justify-between gap-3">
      <Text className="text-sm text-neutral-600 dark:text-neutral-400">{label}</Text>
      <Text className="flex-1 text-right text-sm font-medium text-neutral-900 dark:text-neutral-100">{value}</Text>
    </View>
  );
}

export default function SettingsScreen() {
  const version = Constants.expoConfig?.version ?? "—";

  const healthQuery = useQuery({
    queryKey: ["health"],
    queryFn: () => getHealth(),
    retry: false,
  });

  const scanStatusQuery = useQuery({
    queryKey: ["scan", "status"],
    queryFn: () => scanStatus(),
    retry: false,
  });

  const scanMutation = useScan();
  const { shuffleShorts, setShuffleShorts } = useAppPreferences();
  const lastRun = scanStatusQuery.data?.lastRun ?? null;

  const handleScan = (full: boolean) => {
    scanMutation.mutate(full, {
      onSuccess: () => {
        void scanStatusQuery.refetch();
      },
    });
  };

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <ScrollView contentContainerClassName="gap-4 p-4">
        <View className="gap-1">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">Ajustes</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            Revisá la conexión con el servidor y dispará escaneos de la biblioteca.
          </Text>
        </View>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Servidor</Text>
          <Input
            label="URL del backend"
            value={API_URL}
            editable={false}
            hint="Se cambia definiendo EXPO_PUBLIC_API_URL antes de compilar o iniciar la app."
          />
        </Card>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Estado del servidor</Text>
          {healthQuery.isPending ? (
            <Loading message="Consultando el servidor…" />
          ) : healthQuery.isError ? (
            <View className="gap-3">
              <Text className="text-sm text-red-600 dark:text-red-400">
                No se pudo contactar el servidor en {API_URL}. {errorMessage(healthQuery.error)}
              </Text>
              <Button variant="secondary" loading={healthQuery.isFetching} onPress={() => void healthQuery.refetch()}>
                Reintentar
              </Button>
            </View>
          ) : healthQuery.data ? (
            <View className="gap-3">
              <View className="gap-2">
                <Row label="Estado" value={healthQuery.data.status} />
                <Row label="Versión del servidor" value={healthQuery.data.version} />
                <Row label="Base de datos" value={healthQuery.data.database} />
                <Row label="Raíz de medios" value={healthQuery.data.mediaRoot} />
              </View>
              <Button variant="secondary" loading={healthQuery.isFetching} onPress={() => void healthQuery.refetch()}>
                Actualizar
              </Button>
            </View>
          ) : null}
        </Card>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Biblioteca</Text>
          <Button loading={scanMutation.isPending} onPress={() => handleScan(false)}>
            Escanear biblioteca
          </Button>
          <Button variant="secondary" loading={scanMutation.isPending} onPress={() => handleScan(true)}>
            Escaneo completo
          </Button>

          {scanMutation.isPending ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">Escaneando la biblioteca…</Text>
          ) : scanMutation.isError ? (
            <Text className="text-sm text-red-600 dark:text-red-400">
              El escaneo falló. {errorMessage(scanMutation.error)}
            </Text>
          ) : scanMutation.isSuccess && scanMutation.data ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">
              Escaneo terminado: {scanMutation.data.found} encontrados, {scanMutation.data.created} creados,{" "}
              {scanMutation.data.updated} actualizados, {scanMutation.data.missing} faltantes,{" "}
              {scanMutation.data.errors} errores.
            </Text>
          ) : null}

          <Text className="text-sm font-semibold text-neutral-900 dark:text-neutral-100">Último escaneo</Text>

          {scanStatusQuery.isPending ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">Consultando el último escaneo…</Text>
          ) : scanStatusQuery.isError ? (
            <View className="gap-2">
              <Text className="text-sm text-red-600 dark:text-red-400">
                No se pudo consultar el último escaneo. {errorMessage(scanStatusQuery.error)}
              </Text>
              <Button
                variant="secondary"
                size="sm"
                loading={scanStatusQuery.isFetching}
                onPress={() => void scanStatusQuery.refetch()}
              >
                Reintentar
              </Button>
            </View>
          ) : lastRun === null ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">Todavía no se escaneó</Text>
          ) : (
            <View className="gap-2">
              {scanStatusQuery.data?.running ? (
                <Text className="text-sm text-neutral-600 dark:text-neutral-400">Escaneo en curso…</Text>
              ) : null}
              <Row label="Fecha" value={formatDate(lastRun.endedAt ?? lastRun.startedAt)} />
              <Row label="Encontrados" value={String(lastRun.found)} />
              <Row label="Creados" value={String(lastRun.created)} />
              <Row label="Actualizados" value={String(lastRun.updated)} />
              <Row label="Faltantes" value={String(lastRun.missing)} />
              <Row label="Errores" value={String(lastRun.errors)} />
              {lastRun.message ? <Row label="Mensaje" value={lastRun.message} /> : null}
            </View>
          )}
        </Card>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Shorts</Text>
          <View className="flex-row items-center justify-between gap-3">
            <View className="flex-1 gap-1">
              <Text className="text-sm font-medium text-neutral-900 dark:text-neutral-100">Orden aleatorio</Text>
              <Text className="text-xs text-neutral-600 dark:text-neutral-400">
                Al scrollear o al terminar un video, salta a cualquier short.
              </Text>
            </View>
            <Switch
              value={shuffleShorts}
              onValueChange={setShuffleShorts}
              trackColor={{ false: "#d4d4d4", true: "#2563eb" }}
              thumbColor="#ffffff"
              accessibilityLabel="Orden aleatorio en Shorts"
            />
          </View>
        </Card>

        <Card className="gap-2">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Aplicación</Text>
          <Row label="Versión de la app" value={version} />
        </Card>
      </ScrollView>
    </SafeAreaView>
  );
}
