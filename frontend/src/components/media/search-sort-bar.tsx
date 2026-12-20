import { useColorScheme } from "nativewind";
import { Pressable, View } from "react-native";
import { Icon } from "@/components/ui/icon";
import { Input } from "@/components/ui/input";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import type { SearchSortBarProps } from "@/interfaces";

export function SearchSortBar({
  placeholder,
  search,
  onChangeSearch,
  order,
  onToggleOrder,
}: SearchSortBarProps) {
  const { colorScheme } = useColorScheme();
  const iconColor = colorScheme === "dark" ? "#a3a3a3" : COLORS.muted;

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
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={order === "asc" ? TEXTS.sort.ascA11y : TEXTS.sort.descA11y}
        accessibilityState={{ selected: order === "desc" }}
        onPress={onToggleOrder}
        className="h-10 w-10 items-center justify-center rounded-md border border-neutral-300 bg-white active:opacity-80 dark:border-neutral-700 dark:bg-neutral-900"
      >
        <Icon name={order === "asc" ? "arrow-up" : "arrow-down"} size={20} color={iconColor} />
      </Pressable>
    </View>
  );
}
