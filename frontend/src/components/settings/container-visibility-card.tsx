import { useMemo, useState } from "react";
import { Modal, Pressable, ScrollView, Text, useWindowDimensions, View } from "react-native";
import { Card } from "@/components/ui/card";
import { ErrorState } from "@/components/ui/error-state";
import { Icon } from "@/components/ui/icon";
import { Loading } from "@/components/ui/loading";
import { SectionTitle } from "@/components/ui/section-title";
import { Switch } from "@/components/ui/switch";
import { TEXTS } from "@/config/texts";
import { useAppPreferences } from "@/context/app-preferences";
import { useLibraryContainers } from "@/hooks/use-media";
import { useTheme } from "@/hooks/use-theme";
import { buildContainerRows } from "@/utils/containers";
import { errorMessage } from "@/utils/errors";

export function ContainerVisibilityCard() {
  const { chevron } = useTheme();
  const { height } = useWindowDimensions();
  const { excludedContainerIds, setContainerVisible } = useAppPreferences();
  const containersQuery = useLibraryContainers();
  const [visible, setVisible] = useState(false);
  const containerRows = useMemo(
    () => buildContainerRows(containersQuery.data?.items ?? [], excludedContainerIds),
    [containersQuery.data, excludedContainerIds],
  );

  return (
    <>
      <Card className="gap-3">
        <Pressable
          className="flex-row items-center justify-between gap-3"
          onPress={() => setVisible(true)}
          accessibilityRole="button"
          accessibilityLabel={TEXTS.settings.containersOpenA11y}
        >
          <SectionTitle className="flex-1">{TEXTS.settings.containersSection}</SectionTitle>
          <Icon name="chevron-right" size={20} color={chevron} />
        </Pressable>
      </Card>
      <Modal
        visible={visible}
        transparent
        animationType="fade"
        onRequestClose={() => setVisible(false)}
        statusBarTranslucent
      >
        <View className="flex-1 items-center justify-center bg-black/50 p-4">
          <Pressable
            className="absolute bottom-0 left-0 right-0 top-0"
            onPress={() => setVisible(false)}
            accessible={false}
          />
          <View
            accessibilityViewIsModal
            style={{ maxHeight: Math.round(height * 0.75) }}
            className="w-full max-w-md gap-3 rounded-2xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900"
          >
            <View className="flex-row items-center justify-between gap-3">
              <SectionTitle className="flex-1">{TEXTS.settings.containersSection}</SectionTitle>
              <Pressable
                onPress={() => setVisible(false)}
                accessibilityRole="button"
                accessibilityLabel={TEXTS.settings.containersCloseA11y}
                className="h-9 w-9 items-center justify-center rounded-full active:bg-neutral-100 dark:active:bg-neutral-800"
              >
                <Icon name="x" size={20} color={chevron} />
              </Pressable>
            </View>
            <Text className="text-xs text-neutral-600 dark:text-neutral-400">
              {TEXTS.settings.containersDescription}
            </Text>
            {containersQuery.isPending ? (
              <Loading message={TEXTS.settings.containersLoading} />
            ) : containersQuery.isError ? (
              <ErrorState
                variant="inline"
                title={TEXTS.settings.containersLoadErrorTitle}
                description={errorMessage(containersQuery.error)}
                onRetry={() => void containersQuery.refetch()}
                retryLoading={containersQuery.isFetching}
              />
            ) : containerRows.length === 0 ? (
              <Text className="text-sm text-neutral-600 dark:text-neutral-400">
                {TEXTS.settings.containersEmptyDescription}
              </Text>
            ) : (
              <ScrollView
                style={{ flexShrink: 1 }}
                showsVerticalScrollIndicator={false}
                contentContainerClassName="gap-1"
              >
                {containerRows.map((row) => {
                  const hiddenByAncestor = row.ancestorHidden;
                  const checked = !hiddenByAncestor && !excludedContainerIds.includes(row.id);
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
                        checked={checked}
                        disabled={hiddenByAncestor}
                        onCheckedChange={(nextChecked) =>
                          setContainerVisible(row.id, nextChecked)
                        }
                        accessibilityLabel={
                          hiddenByAncestor
                            ? TEXTS.settings.containerAncestorHiddenA11y(row.title)
                            : TEXTS.settings.containerVisibleA11y(row.title)
                        }
                      />
                    </View>
                  );
                })}
              </ScrollView>
            )}
          </View>
        </View>
      </Modal>
    </>
  );
}
