import { useQuery } from "@tanstack/react-query";
import Constants from "expo-constants";
import { useMemo, useState } from "react";
import { Pressable, ScrollView, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Icon } from "@/components/ui/icon";
import { Input } from "@/components/ui/input";
import { Loading } from "@/components/ui/loading";
import { Switch } from "@/components/ui/switch";
import { DEFAULT_API_URL, normalizeApiUrl } from "@/config/env";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { useLibraryContainers } from "@/hooks/use-media";
import { ApiError, getHealth, type LibraryContainer } from "@/utils/api";

function errorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    return error.message;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return TEXTS.common.unexpectedError;
}

function Row({ label, value }: { label: string; value: string }) {
  return (
    <View className="flex-row items-start justify-between gap-3">
      <Text className="text-sm text-neutral-600 dark:text-neutral-400">{label}</Text>
      <Text className="flex-1 text-right text-sm font-medium text-neutral-900 dark:text-neutral-100">{value}</Text>
    </View>
  );
}

interface ContainerRow {
  id: number;
  title: string;
  depth: number;
  ancestorHidden: boolean;
}

function buildContainerRows(containers: LibraryContainer[], excludedIds: number[]): ContainerRow[] {
  const excluded = new Set(excludedIds);
  const nodes = new Map<
    number,
    { id: number; title: string; parentId: number | null; children: number[] }
  >();
  for (const container of containers) {
    nodes.set(container.id, {
      id: container.id,
      title: container.title,
      parentId: container.parentId,
      children: [],
    });
  }

  const roots: number[] = [];
  for (const container of containers) {
    const parentId = container.parentId;
    if (parentId !== null && parentId !== container.id && nodes.has(parentId)) {
      nodes.get(parentId)?.children.push(container.id);
    } else {
      roots.push(container.id);
    }
  }

  const sortIds = (ids: number[]) => {
    ids.sort((leftId, rightId) => {
      const left = nodes.get(leftId);
      const right = nodes.get(rightId);
      if (!left || !right) {
        return leftId - rightId;
      }
      const byTitle = left.title.localeCompare(right.title, "es", { sensitivity: "base" });
      return byTitle !== 0 ? byTitle : left.id - right.id;
    });
  };

  sortIds(roots);
  for (const node of nodes.values()) {
    sortIds(node.children);
  }

  const rows: ContainerRow[] = [];
  const visited = new Set<number>();
  const visit = (id: number, depth: number, ancestorHidden: boolean) => {
    if (visited.has(id)) {
      return;
    }
    visited.add(id);
    const node = nodes.get(id);
    if (!node) {
      return;
    }
    rows.push({ id: node.id, title: node.title, depth, ancestorHidden });
    const hideChildren = ancestorHidden || excluded.has(id);
    for (const childId of node.children) {
      visit(childId, depth + 1, hideChildren);
    }
  };

  for (const id of roots) {
    visit(id, 0, false);
  }
  for (const id of nodes.keys()) {
    visit(id, 0, false);
  }

  return rows;
}

export default function SettingsScreen() {
  const version = Constants.expoConfig?.version ?? "—";

  const {
    serverUrl,
    updateServerUrl,
    shuffleShorts,
    setShuffleShorts,
    excludedContainerIds,
    setContainerVisible,
  } = useAppPreferences();
  const [containersOpen, setContainersOpen] = useState(false);
  const [serverInput, setServerInput] = useState(serverUrl);
  const [serverError, setServerError] = useState<string | null>(null);

  const healthQuery = useQuery({
    queryKey: ["health", serverUrl],
    queryFn: () => getHealth(),
    retry: false,
  });

  const containersQuery = useLibraryContainers();
  const containerRows = useMemo(
    () => buildContainerRows(containersQuery.data?.items ?? [], excludedContainerIds),
    [containersQuery.data, excludedContainerIds],
  );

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
          <View className="gap-2 mt-2">
            <Button onPress={handleSaveServer}>
              {TEXTS.settings.backendUrlSave}
            </Button>
            {serverUrl !== DEFAULT_API_URL ? (
              <Button variant="secondary" onPress={handleResetServer}>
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
        <Pressable
          className="flex-row items-center justify-between gap-3"
          onPress={() => setContainersOpen((open) => !open)}
          accessibilityRole="button"
          accessibilityState={{ expanded: containersOpen }}
          accessibilityLabel={TEXTS.settings.containersToggleA11y(containersOpen)}
        >
          <Text className="flex-1 text-base font-semibold text-neutral-900 dark:text-neutral-100">
            {TEXTS.settings.containersSection}
          </Text>
          <View style={{ transform: [{ rotate: containersOpen ? "90deg" : "0deg" }] }}>
            <Icon name="chevron-right" size={20} color="#a3a3a3" />
          </View>
        </Pressable>
        {containersOpen ? (
          <View className="gap-3">
            <Text className="text-xs text-neutral-600 dark:text-neutral-400">
              {TEXTS.settings.containersDescription}
            </Text>
            {containersQuery.isPending ? (
              <Loading message={TEXTS.settings.containersLoading} />
            ) : containersQuery.isError ? (
              <View className="gap-3">
                <Text className="text-sm font-medium text-red-600 dark:text-red-400">
                  {TEXTS.settings.containersLoadErrorTitle}
                </Text>
                <Text className="text-sm text-red-600 dark:text-red-400">
                  {errorMessage(containersQuery.error)}
                </Text>
                <Button
                  variant="secondary"
                  loading={containersQuery.isFetching}
                  onPress={() => void containersQuery.refetch()}
                >
                  {TEXTS.common.retry}
                </Button>
              </View>
            ) : containerRows.length === 0 ? (
              <Text className="text-sm text-neutral-600 dark:text-neutral-400">
                {TEXTS.settings.containersEmptyDescription}
              </Text>
            ) : (
              <View className="gap-1">
                {containerRows.map((row) => {
                  const hiddenByAncestor = row.ancestorHidden;
                  const visible = !hiddenByAncestor && !excludedContainerIds.includes(row.id);
                  return (
                    <View
                      key={row.id}
                      className="flex-row items-center justify-between gap-3 py-1.5"
                      style={{ paddingLeft: row.depth * 16 }}
                    >
                      <Text
                        numberOfLines={1}
                        className={
                          hiddenByAncestor
                            ? "flex-1 text-sm text-neutral-400 dark:text-neutral-600"
                            : "flex-1 text-sm text-neutral-900 dark:text-neutral-100"
                        }
                      >
                        {row.title}
                      </Text>
                      <Switch
                        checked={visible}
                        disabled={hiddenByAncestor}
                        onCheckedChange={(checked) => setContainerVisible(row.id, checked)}
                        accessibilityLabel={
                          hiddenByAncestor
                            ? TEXTS.settings.containerAncestorHiddenA11y(row.title)
                            : TEXTS.settings.containerVisibleA11y(row.title)
                        }
                      />
                    </View>
                  );
                })}
              </View>
            )}
          </View>
        ) : null}
      </Card>

      <Card className="gap-2">
        <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">{TEXTS.settings.appSection}</Text>
        <Row label={TEXTS.settings.appVersionLabel} value={version} />
      </Card>
    </ScrollView>
    </SafeAreaView>
  );
}
