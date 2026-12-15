import { useQuery } from "@tanstack/react-query";
import Constants from "expo-constants";
import { ScrollView, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Loading } from "@/components/ui/loading";
import { Switch } from "@/components/ui/switch";
import { API_URL } from "@/config/env";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { AnimatedScreen } from "@/components/ui/animated-screen";
import { useHorizontalTabSwipe } from "@/hooks/use-tab-swipe";
import { useScan } from "@/hooks/use-media";
import { ApiError, getHealth, scanStatus } from "@/utils/api";

function errorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    return error.message;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return TEXTS.common.unexpectedError;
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
  const { shuffleShorts, setShuffleShorts, showNsfw, setShowNsfw } = useAppPreferences();
  const tabSwipe = useHorizontalTabSwipe();
  const lastRun = scanStatusQuery.data?.lastRun ?? null;

  const handleScan = (full: boolean) => {
    scanMutation.mutate(full, {
      onSuccess: () => {
        void scanStatusQuery.refetch();
      },
    });
  };

  return (
    <AnimatedScreen>
      <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]} {...tabSwipe}>
      <ScrollView contentContainerClassName="gap-4 p-4" contentContainerStyle={{ paddingBottom: 120 }}>
        <View className="gap-1">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{TEXTS.settings.title}</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            {TEXTS.settings.subtitle}
          </Text>
        </View>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.serverSection}</Text>
          <View className="gap-1.5">
            <Text className="text-sm font-medium text-neutral-900 dark:text-neutral-100">
              {TEXTS.settings.backendUrlLabel}
            </Text>
            <Input value={API_URL} editable={false} />
            <Text className="text-xs text-neutral-500 dark:text-neutral-400">
              {TEXTS.settings.backendUrlHint}
            </Text>
          </View>
        </Card>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.serverStatusSection}</Text>
          {healthQuery.isPending ? (
            <Loading message={TEXTS.settings.checkingServer} />
          ) : healthQuery.isError ? (
            <View className="gap-3">
              <Text className="text-sm text-red-600 dark:text-red-400">
                {TEXTS.settings.serverUnreachable(API_URL, errorMessage(healthQuery.error))}
              </Text>
              <Button variant="secondary" loading={healthQuery.isFetching} onPress={() => void healthQuery.refetch()}>
                {TEXTS.common.retry}
              </Button>
            </View>
          ) : healthQuery.data ? (
            <View className="gap-3">
              <View className="gap-2">
                <Row label={TEXTS.settings.statusLabel} value={healthQuery.data.status} />
                <Row label={TEXTS.settings.serverVersionLabel} value={healthQuery.data.version} />
                <Row label={TEXTS.settings.databaseLabel} value={healthQuery.data.database} />
                <Row label={TEXTS.settings.mediaRootLabel} value={healthQuery.data.mediaRoot} />
              </View>
              <Button variant="secondary" loading={healthQuery.isFetching} onPress={() => void healthQuery.refetch()}>
                {TEXTS.common.update}
              </Button>
            </View>
          ) : null}
        </Card>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.librarySection}</Text>
          <Button loading={scanMutation.isPending} onPress={() => handleScan(false)}>
            {TEXTS.settings.scanLibrary}
          </Button>
          <Button variant="secondary" loading={scanMutation.isPending} onPress={() => handleScan(true)}>
            {TEXTS.settings.scanFull}
          </Button>

          {scanMutation.isPending ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">{TEXTS.settings.scanning}</Text>
          ) : scanMutation.isError ? (
            <Text className="text-sm text-red-600 dark:text-red-400">
              {TEXTS.settings.scanFailed(errorMessage(scanMutation.error))}
            </Text>
          ) : scanMutation.isSuccess && scanMutation.data ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">
              {TEXTS.settings.scanFinished(scanMutation.data)}
            </Text>
          ) : null}

          <Text className="text-sm font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.lastScanLabel}</Text>

          {scanStatusQuery.isPending ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">{TEXTS.settings.checkingLastScan}</Text>
          ) : scanStatusQuery.isError ? (
            <View className="gap-2">
              <Text className="text-sm text-red-600 dark:text-red-400">
                {TEXTS.settings.lastScanError} {errorMessage(scanStatusQuery.error)}
              </Text>
              <Button
                variant="secondary"
                size="sm"
                loading={scanStatusQuery.isFetching}
                onPress={() => void scanStatusQuery.refetch()}
              >
                {TEXTS.common.retry}
              </Button>
            </View>
          ) : lastRun === null ? (
            <Text className="text-sm text-neutral-600 dark:text-neutral-400">{TEXTS.settings.notScannedYet}</Text>
          ) : (
            <View className="gap-2">
              {scanStatusQuery.data?.running ? (
                <Text className="text-sm text-neutral-600 dark:text-neutral-400">{TEXTS.settings.scanRunning}</Text>
              ) : null}
              <Row label={TEXTS.settings.dateLabel} value={formatDate(lastRun.endedAt ?? lastRun.startedAt)} />
              <Row label={TEXTS.settings.foundLabel} value={String(lastRun.found)} />
              <Row label={TEXTS.settings.createdLabel} value={String(lastRun.created)} />
              <Row label={TEXTS.settings.updatedLabel} value={String(lastRun.updated)} />
              <Row label={TEXTS.settings.missingLabel} value={String(lastRun.missing)} />
              <Row label={TEXTS.settings.errorsLabel} value={String(lastRun.errors)} />
              {lastRun.message ? <Row label={TEXTS.settings.messageLabel} value={lastRun.message} /> : null}
            </View>
          )}

          <View className="flex-row items-center justify-between gap-3">
            <View className="flex-1 gap-1">
              <Text className="text-sm font-medium text-neutral-900 dark:text-neutral-100">
                {TEXTS.settings.nsfwLabel}
              </Text>
              <Text className="text-xs text-neutral-600 dark:text-neutral-400">
                {TEXTS.settings.nsfwDescription}
              </Text>
            </View>
            <Switch
              checked={showNsfw}
              onCheckedChange={setShowNsfw}
              accessibilityLabel={TEXTS.settings.nsfwA11y}
            />
          </View>
        </Card>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.shortsSection}</Text>
          <View className="flex-row items-center justify-between gap-3">
            <View className="flex-1 gap-1">
              <Text className="text-sm font-medium text-neutral-900 dark:text-neutral-100">{TEXTS.settings.shuffleLabel}</Text>
              <Text className="text-xs text-neutral-600 dark:text-neutral-400">
                {TEXTS.settings.shuffleDescription}
              </Text>
            </View>
            <Switch
              checked={shuffleShorts}
              onCheckedChange={setShuffleShorts}
              accessibilityLabel={TEXTS.settings.shuffleA11y}
            />
          </View>
        </Card>

        <Card className="gap-2">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.appSection}</Text>
          <Row label={TEXTS.settings.appVersionLabel} value={version} />
        </Card>
      </ScrollView>
      </SafeAreaView>
    </AnimatedScreen>
  );
}
