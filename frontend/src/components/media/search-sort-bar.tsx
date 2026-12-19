import { useColorScheme } from "nativewind";
import { useState } from "react";
import { Modal, Pressable, Text, View } from "react-native";
import { Button } from "@/components/ui/button";
import { Chip } from "@/components/ui/chip";
import { Icon } from "@/components/ui/icon";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import type { SearchSortBarProps, SortOrder } from "@/interfaces";
import { cn } from "@/utils/cn";

const ORDER_OPTIONS: SortOrder[] = ["asc", "desc"];

const ORDER_LABELS: Record<SortOrder, string> = {
  asc: TEXTS.sort.orderAsc,
  desc: TEXTS.sort.orderDesc,
};

export function SearchSortBar<T extends string>({
  placeholder,
  search,
  onChangeSearch,
  options,
  sort,
  order,
  onChangeSort,
  onToggleOrder,
}: SearchSortBarProps<T>) {
  const [sortOpen, setSortOpen] = useState(false);
  const { colorScheme } = useColorScheme();
  const iconColor = sortOpen ? COLORS.accent : colorScheme === "dark" ? "#a3a3a3" : COLORS.muted;

  const closeSort = () => setSortOpen(false);

  return (
    <>
      <View className="flex-row items-center gap-2">
        <View className="flex-1">
          <Input
            placeholder={placeholder}
            value={search}
            onChangeText={onChangeSearch}
            autoCapitalize="none"
            autoCorrect={false}
            returnKeyType="search"
          />
        </View>
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={TEXTS.sort.buttonA11y}
          accessibilityState={{ expanded: sortOpen }}
          onPress={() => setSortOpen(true)}
          className={cn(
            "h-10 w-10 items-center justify-center rounded-md border active:opacity-80",
            sortOpen
              ? "border-blue-500 bg-blue-50 dark:border-blue-400 dark:bg-blue-950"
              : "border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900",
          )}
        >
          <Icon name="sort" size={20} color={iconColor} />
        </Pressable>
      </View>
      <Modal
        visible={sortOpen}
        accessibilityViewIsModal
        transparent
        animationType="fade"
        onRequestClose={closeSort}
        statusBarTranslucent
      >
        <Pressable onPress={closeSort} className="flex-1 items-center justify-center bg-black/50 px-6">
          <Pressable
            onPress={(event) => {
              event.stopPropagation();
            }}
            className="w-full max-w-sm gap-4 rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900"
          >
            <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">
              {TEXTS.sort.label}
            </Text>
            <View className="flex-row flex-wrap gap-2">
              {options.map((option) => (
                <Chip
                  key={option.value}
                  label={option.label}
                  selected={sort === option.value}
                  onPress={() => onChangeSort(option.value)}
                />
              ))}
            </View>
            <View className="flex-row flex-wrap gap-2">
              {ORDER_OPTIONS.map((option) => (
                <Chip
                  key={option}
                  label={ORDER_LABELS[option]}
                  selected={order === option}
                  onPress={() => {
                    if (order !== option) {
                      onToggleOrder();
                    }
                  }}
                />
              ))}
            </View>
            <View className="flex-row justify-end">
              <Button variant="secondary" size="sm" onPress={closeSort}>
                {TEXTS.sort.close}
              </Button>
            </View>
          </Pressable>
        </Pressable>
      </Modal>
    </>
  );
}
