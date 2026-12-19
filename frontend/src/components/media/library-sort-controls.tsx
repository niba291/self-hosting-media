import { ScrollView, Text, View } from "react-native";
import { Chip } from "@/components/ui/chip";
import { TEXTS } from "@/config/texts";
import type { LibrarySortControlsProps, MediaSort, SortOrder } from "@/interfaces";

const SORT_OPTIONS: MediaSort[] = ["added", "title", "year", "lastWatched"];

const ORDER_LABELS: Record<SortOrder, string> = {
  asc: TEXTS.library.orderAsc,
  desc: TEXTS.library.orderDesc,
};

const NEXT_ORDER: Record<SortOrder, SortOrder> = {
  asc: "desc",
  desc: "asc",
};

export function LibrarySortControls({
  sort,
  order,
  onChangeSort,
  onToggleOrder,
}: LibrarySortControlsProps) {
  return (
    <View className="gap-1.5">
      <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
        {TEXTS.library.sortLabel}
      </Text>
      <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={{ gap: 8 }}>
        {SORT_OPTIONS.map((option) => (
          <Chip
            key={option}
            label={TEXTS.library.sort[option]}
            selected={sort === option}
            onPress={() => onChangeSort(option)}
          />
        ))}
        <Chip
          label={ORDER_LABELS[order]}
          onPress={onToggleOrder}
          accessibilityLabel={TEXTS.library.toggleOrderA11y(ORDER_LABELS[NEXT_ORDER[order]])}
        />
      </ScrollView>
    </View>
  );
}
