import { useState } from "react";
import { Text, View } from "react-native";
import { SearchSortBar } from "@/components/media/search-sort-bar";
import { TagFilterDialog } from "@/components/media/tag-filter-dialog";
import { SectionTitle } from "@/components/ui/section-title";
import { TEXTS } from "@/config/texts";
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
  order,
  onToggleOrder,
}: MediaBrowseHeaderProps) {
  const [tagsDialogVisible, setTagsDialogVisible] = useState(false);

  return (
    <View className="gap-3 px-4 pb-1 pt-4">
      <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">{title}</Text>
      {children}
      <SearchSortBar
        placeholder={searchPlaceholder}
        search={searchText}
        onChangeSearch={onChangeSearchText}
        order={order}
        onToggleOrder={onToggleOrder}
        tagsActive={selectedTag !== undefined}
        onOpenTags={() => setTagsDialogVisible(true)}
        tagsA11yLabel={
          selectedTag !== undefined
            ? TEXTS.library.tagsFilterActiveA11y(selectedTag)
            : undefined
        }
      />
      {listTitle ? <SectionTitle>{listTitle}</SectionTitle> : null}
      <TagFilterDialog
        visible={tagsDialogVisible}
        tags={tags}
        selected={selectedTag}
        onSelect={onSelectTag}
        onClose={() => setTagsDialogVisible(false)}
      />
    </View>
  );
}
