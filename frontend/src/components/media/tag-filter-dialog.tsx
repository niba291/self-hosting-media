import { Modal, Pressable, ScrollView, Text, useWindowDimensions, View } from "react-native";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { TagFilterDialogProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function TagFilterDialog({
  visible,
  tags,
  selected,
  onSelect,
  onClose,
}: TagFilterDialogProps) {
  const { height } = useWindowDimensions();
  const { accent, muted } = useTheme();
  const available = tags.filter((tag) => (tag.count ?? 0) > 0);

  return (
    <Modal
      visible={visible}
      transparent
      animationType="fade"
      onRequestClose={onClose}
      statusBarTranslucent
    >
      <View className="flex-1 items-center justify-center bg-black/50 p-4">
        <Pressable
          className="absolute bottom-0 left-0 right-0 top-0"
          onPress={onClose}
          accessible={false}
        />
        <View
          accessibilityViewIsModal
          style={{ maxHeight: Math.round(height * 0.75) }}
          className="w-full max-w-md gap-3 rounded-2xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900"
        >
          <View className="flex-row items-center justify-between gap-3">
            <Text className="flex-1 text-lg font-bold text-neutral-900 dark:text-neutral-50">
              {TEXTS.library.tagsDialogTitle}
            </Text>
            <Pressable
              onPress={onClose}
              accessibilityRole="button"
              accessibilityLabel={TEXTS.library.tagsDialogCloseA11y}
              className="h-9 w-9 items-center justify-center rounded-full active:bg-neutral-100 dark:active:bg-neutral-800"
            >
              <Icon name="x" size={20} color={muted} />
            </Pressable>
          </View>
          {available.length === 0 ? (
            <Text className="py-2 text-sm text-neutral-600 dark:text-neutral-400">
              {TEXTS.library.tagsDialogEmpty}
            </Text>
          ) : (
            <ScrollView
              style={{ flexShrink: 1 }}
              showsVerticalScrollIndicator={false}
              contentContainerClassName="gap-1"
            >
              <TagOption
                label={TEXTS.library.tagsDialogAll}
                selected={selected === undefined}
                onPress={() => {
                  onSelect(undefined);
                  onClose();
                }}
                accent={accent}
              />
              {available.map((tag) => {
                const isSelected = selected === tag.name;
                return (
                  <TagOption
                    key={tag.id}
                    label={tag.name}
                    count={tag.count ?? 0}
                    selected={isSelected}
                    onPress={() => {
                      onSelect(isSelected ? undefined : tag.name);
                      onClose();
                    }}
                    accent={accent}
                  />
                );
              })}
            </ScrollView>
          )}
        </View>
      </View>
    </Modal>
  );
}

function TagOption({
  label,
  count,
  selected,
  onPress,
  accent,
}: {
  label: string;
  count?: number;
  selected: boolean;
  onPress: () => void;
  accent: string;
}) {
  return (
    <Pressable
      accessibilityRole="radio"
      accessibilityState={{ selected, checked: selected }}
      onPress={onPress}
      className={cn(
        "flex-row items-center justify-between gap-3 rounded-lg px-3 py-2.5 active:bg-neutral-100 dark:active:bg-neutral-800",
        selected && "bg-primary-soft",
      )}
    >
      <View className="flex-1 flex-row items-center gap-2">
        <Text
          numberOfLines={1}
          className={cn(
            "flex-1 text-sm",
            selected
              ? "font-semibold text-accent"
              : "text-neutral-900 dark:text-neutral-100",
          )}
        >
          {label}
        </Text>
        {count !== undefined ? (
          <Text className="text-xs text-neutral-500 dark:text-neutral-400">{count}</Text>
        ) : null}
      </View>
      {selected ? <Icon name="check" size={18} color={accent} /> : <View style={{ width: 18 }} />}
    </Pressable>
  );
}
