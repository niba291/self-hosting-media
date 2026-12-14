import { ScrollView, Text, View } from "react-native";
import { Chip } from "@/components/ui/chip";
import { TEXTS } from "@/config/texts";
import type { Tag } from "@/utils/api";

export interface TagChipsProps {
  tags: Tag[];
  selected: string | undefined;
  onSelect: (name: string | undefined) => void;
}

export function TagChips({ tags, selected, onSelect }: TagChipsProps) {
  const visible = tags.filter((tag) => (tag.count ?? 0) > 0);

  if (visible.length === 0) {
    return null;
  }

  return (
    <View className="gap-1.5">
      <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
        {TEXTS.common.tagsLabel}
      </Text>
      <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={{ gap: 8 }}>
        {visible.map((tag) => (
          <Chip
            key={tag.id}
            label={`${tag.name} (${tag.count ?? 0})`}
            selected={selected === tag.name}
            onPress={() => onSelect(selected === tag.name ? undefined : tag.name)}
          />
        ))}
      </ScrollView>
    </View>
  );
}
