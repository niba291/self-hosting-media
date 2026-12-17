import { useQuery } from "@tanstack/react-query";
import Constants from "expo-constants";
import { useState } from "react";
import { ScrollView, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { ContainerVisibilityCard } from "@/components/settings/container-visibility-card";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Loading } from "@/components/ui/loading";
import { Switch } from "@/components/ui/switch";
import { DEFAULT_API_URL, normalizeApiUrl } from "@/config/env";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { getHealth } from "@/utils/api";
import { errorMessage } from "@/utils/errors";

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

  const {
    serverUrl,
    updateServerUrl,
    shuffleShorts,
    setShuffleShorts,
    autoRotateByAspectRatio,
    setAutoRotateByAspectRatio,
  } = useAppPreferences();
  const [serverInput, setServerInput] = useState(serverUrl);
  const [serverError, setServerError] = useState<string | null>(null);

  const healthQuery = useQuery({
    queryKey: ["health", serverUrl],
    queryFn: () => getHealth(),
    retry: false,
  });

  const handleSaveServer = () => {
    const normalized = normalizeApiUrl(serverInput);
    if (normalized === null) {
      setServerError(TEXTS.settings.backendUrlInvalid);
      return;
    }
    setServerError(null);
    setServerInput(normalized);
    if (normalized !== serverUrl) {
      updateServerUrl(normalized);
    }
  };

  const handleResetServer = () => {
    setServerError(null);
    setServerInput(DEFAULT_API_URL);
    if (serverUrl !== DEFAULT_API_URL) {
      updateServerUrl(DEFAULT_API_URL);
    }
  };

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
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
          <Input
            value={serverInput}
            onChangeText={(text) => {
              setServerInput(text);
              if (serverError !== null) {
                setServerError(null);
              }
            }}
            onSubmitEditing={handleSaveServer}
            autoCapitalize="none"
            autoCorrect={false}
            keyboardType="url"
            returnKeyType="done"
            accessibilityLabel={TEXTS.settings.backendUrlLabel}
          />
          {serverError !== null ? (
            <Text className="text-xs text-red-600 dark:text-red-400">{serverError}</Text>
          ) : null}
          <Text className="text-xs text-neutral-500 dark:text-neutral-400">
            {TEXTS.settings.backendUrlHint}
          </Text>
          <View className="flex-row flex-wrap gap-2">
            <Button size="sm" onPress={handleSaveServer}>
              {TEXTS.settings.backendUrlSave}
            </Button>
            {serverUrl !== DEFAULT_API_URL ? (
              <Button variant="secondary" size="sm" onPress={handleResetServer}>
                {TEXTS.settings.backendUrlReset}
              </Button>
            ) : null}
          </View>
        </View>
      </Card>

      <Card className="gap-3">
        <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.serverStatusSection}</Text>
        {healthQuery.isPending ? (
          <Loading message={TEXTS.settings.checkingServer} />
        ) : healthQuery.isError ? (
          <View className="gap-3">
            <Text className="text-sm text-red-600 dark:text-red-400">
              {TEXTS.settings.serverUnreachable(serverUrl, errorMessage(healthQuery.error))}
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

      <Card className="gap-3">
        <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">
          {TEXTS.settings.playbackSection}
        </Text>
        <View className="flex-row items-center justify-between gap-3">
          <View className="flex-1 gap-1">
            <Text className="text-sm font-medium text-neutral-900 dark:text-neutral-100">
              {TEXTS.settings.autoRotateLabel}
            </Text>
            <Text className="text-xs text-neutral-600 dark:text-neutral-400">
              {TEXTS.settings.autoRotateDescription}
            </Text>
          </View>
          <Switch
            checked={autoRotateByAspectRatio}
            onCheckedChange={setAutoRotateByAspectRatio}
            accessibilityLabel={TEXTS.settings.autoRotateA11y}
          />
        </View>
      </Card>

      <ContainerVisibilityCard />

      <Card className="gap-2">
        <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.appSection}</Text>
        <Row label={TEXTS.settings.appVersionLabel} value={version} />
      </Card>
    </ScrollView>
    </SafeAreaView>
  );
}
