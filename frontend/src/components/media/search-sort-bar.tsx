import { useColorScheme } from "nativewind";
import { useState } from "react";
import { Pressable, ScrollView, Text, View } from "react-native";
import { Chip } from "@/components/ui/chip";
import { Icon } from "@/components/ui/icon";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import type { SearchSortBarProps, SortOrder } from "@/interfaces";
import { cn } from "@/utils/cn";

const ORDER_LABELS: Record<SortOrder, string> = {
  asc: TEXTS.sort.orderAsc,
  desc: TEXTS.sort.orderDesc,
};

const NEXT_ORDER: Record<SortOrder, SortOrder> = {
  asc: "desc",
  desc: "asc",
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

  return (
    <View className="gap-2">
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
            {TEXTS.sort.label}
          </Text>
          <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={{ gap: 8 }}>
            {options.map((option) => (
              <Chip
                key={option.value}
                label={option.label}
                selected={sort === option.value}
                onPress={() => onChangeSort(option.value)}
              />
            ))}
            <Chip
              label={ORDER_LABELS[order]}
              onPress={onToggleOrder}
              accessibilityLabel={TEXTS.sort.toggleOrderA11y(ORDER_LABELS[NEXT_ORDER[order]])}
            />
          </ScrollView>
        </View>
      ) : null}
    </View>
  );
}
