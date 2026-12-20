import { Text, View } from "react-native";
import { TagChips } from "@/components/media/tag-chips";
import { Input } from "@/components/ui/input";
import { SectionTitle } from "@/components/ui/section-title";
import type { MediaBrowseHeaderProps } from "@/interfaces";

export function MediaBrowseHeader({
  title,
  children,
  searchPlaceholder,
  searchText,
  onChangeSearchText,
  tags,
  selectedTag,
  onSelectTag,
  listTitle,
}: MediaBrowseHeaderProps) {
  return (
    <View className="gap-3 px-4 pb-1 pt-4">
      <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{title}</Text>
      {children}
      <Input
        placeholder={searchPlaceholder}
        value={searchText}
        onChangeText={onChangeSearchText}
        autoCapitalize="none"
        autoCorrect={false}
        returnKeyType="search"
      />
      <TagChips tags={tags} selected={selectedTag} onSelect={onSelectTag} />
      {listTitle ? <SectionTitle>{listTitle}</SectionTitle> : null}
    </View>
  );
}
