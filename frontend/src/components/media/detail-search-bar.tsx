import { useColorScheme } from "nativewind";
import { useState } from "react";
import { Pressable, ScrollView, Text, View } from "react-native";
import { Chip } from "@/components/ui/chip";
import { Icon } from "@/components/ui/icon";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import type { DetailSearchBarProps, DetailSort, SortOrder } from "@/interfaces";
import { cn } from "@/utils/cn";

const SORT_OPTIONS: DetailSort[] = ["episode", "title", "year"];

const ORDER_LABELS: Record<SortOrder, string> = {
  asc: TEXTS.detail.orderAsc,
  desc: TEXTS.detail.orderDesc,
};

const NEXT_ORDER: Record<SortOrder, SortOrder> = {
  asc: "desc",
  desc: "asc",
};

export function DetailSearchBar({
  search,
  onChangeSearch,
  sort,
  order,
  onChangeSort,
  onToggleOrder,
}: DetailSearchBarProps) {
  const [sortOpen, setSortOpen] = useState(false);
  const { colorScheme } = useColorScheme();
  const iconColor = sortOpen ? COLORS.accent : colorScheme === "dark" ? "#a3a3a3" : COLORS.muted;

  return (
    <View className="gap-2">
      <View className="flex-row items-center gap-2">
        <View className="flex-1">
          <Input
            placeholder={TEXTS.library.searchPlaceholder}
            value={search}
            onChangeText={onChangeSearch}
            autoCapitalize="none"
            returnKeyType="search"
          />
        </View>
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={TEXTS.detail.sortA11y}
          accessibilityState={{ expanded: sortOpen }}
          onPress={() => setSortOpen((current) => !current)}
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
      {sortOpen ? (
        <View className="gap-1.5">
          <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
            {TEXTS.detail.sortLabel}
          </Text>
          <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={{ gap: 8 }}>
            {SORT_OPTIONS.map((option) => (
              <Chip
                key={option}
                label={TEXTS.detail.sort[option]}
                selected={sort === option}
                onPress={() => onChangeSort(option)}
              />
            ))}
            <Chip
              label={ORDER_LABELS[order]}
              onPress={onToggleOrder}
              accessibilityLabel={TEXTS.detail.toggleOrderA11y(ORDER_LABELS[NEXT_ORDER[order]])}
            />
          </ScrollView>
        </View>
      ) : null}
    </View>
  );
}
