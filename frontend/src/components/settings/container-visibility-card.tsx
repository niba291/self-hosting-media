import { useMemo, useState } from "react";
import { Pressable, Text, View } from "react-native";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Icon } from "@/components/ui/icon";
import { Loading } from "@/components/ui/loading";
import { Switch } from "@/components/ui/switch";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { useLibraryContainers } from "@/hooks/use-media";
import { buildContainerRows } from "@/utils/containers";
import { errorMessage } from "@/utils/errors";

export function ContainerVisibilityCard() {
  const { excludedContainerIds, setContainerVisible } = useAppPreferences();
  const containersQuery = useLibraryContainers();
  const [open, setOpen] = useState(false);
  const containerRows = useMemo(
    () => buildContainerRows(containersQuery.data?.items ?? [], excludedContainerIds),
    [containersQuery.data, excludedContainerIds],
  );

  return (
    <Card className="gap-3">
      <Pressable
        className="flex-row items-center justify-between gap-3"
        onPress={() => setOpen((current) => !current)}
        accessibilityRole="button"
        accessibilityState={{ expanded: open }}
        accessibilityLabel={TEXTS.settings.containersToggleA11y(open)}
      >
        <Text className="flex-1 text-base font-semibold text-neutral-900 dark:text-neutral-100">
          {TEXTS.settings.containersSection}
        </Text>
        <View style={{ transform: [{ rotate: open ? "90deg" : "0deg" }] }}>
          <Icon name="chevron-right" size={20} color="#a3a3a3" />
        </View>
      </Pressable>
      {open ? (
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
  );
}
