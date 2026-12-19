import { Text, View } from "react-native";
import { TagChips } from "@/components/media/tag-chips";
import { Input } from "@/components/ui/input";
import type { MediaBrowseHeaderProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function MediaBrowseHeader({
  title,
  titleAccessory,
  titleRight,
  children,
  searchPlaceholder,
  searchText,
  onChangeSearchText,
  tags,
  selectedTag,
  onSelectTag,
  listTitle,
  padded = true,
}: MediaBrowseHeaderProps) {
  return (
    <View className={cn("gap-3 pb-1 pt-4", padded && "px-4")}>
      <View className="flex-row items-center justify-between gap-2">
        <View className="flex-row items-center gap-2">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{title}</Text>
          {titleAccessory}
        </View>
        {titleRight ? <View className="flex-row items-center gap-3">{titleRight}</View> : null}
      </View>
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
      {listTitle ? (
        <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">
          {listTitle}
        </Text>
      ) : null}
    </View>
  );
}
