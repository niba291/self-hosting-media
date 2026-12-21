import { Pressable, View } from "react-native";
import { Icon } from "@/components/ui/icon";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { SearchSortBarProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function SearchSortBar({
  placeholder,
  search,
  onChangeSearch,
  order,
  onToggleOrder,
  tagsActive = false,
  onOpenTags,
  tagsA11yLabel,
}: SearchSortBarProps) {
  const { accent, muted } = useTheme();

  return (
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
      {onOpenTags ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={tagsA11yLabel ?? TEXTS.library.tagsFilterA11y}
          accessibilityState={{ selected: tagsActive }}
          onPress={onOpenTags}
          className={cn(
            "h-10 w-10 items-center justify-center rounded-md border active:opacity-80",
            tagsActive
              ? "border-accent bg-primary-soft"
              : "border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900",
          )}
        >
          <Icon name="filter" size={20} color={tagsActive ? accent : muted} />
        </Pressable>
      ) : null}
      {onToggleOrder && order ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={order === "asc" ? TEXTS.sort.ascA11y : TEXTS.sort.descA11y}
          accessibilityState={{ selected: order === "desc" }}
          onPress={onToggleOrder}
          className="h-10 w-10 items-center justify-center rounded-md border border-neutral-300 bg-white active:opacity-80 dark:border-neutral-700 dark:bg-neutral-900"
        >
          <Icon name={order === "asc" ? "arrow-up" : "arrow-down"} size={20} color={muted} />
        </Pressable>
      ) : null}
    </View>
  );
}
