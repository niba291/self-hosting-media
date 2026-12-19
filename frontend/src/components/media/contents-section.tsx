import { Text, View } from "react-native";
import { SearchSortBar } from "@/components/media/search-sort-bar";
import { Tabs } from "@/components/ui/tabs";
import { TEXTS } from "@/config/texts";
import type { ContentsSectionProps } from "@/interfaces";

export function ContentsSection({
  title,
  filters,
  search,
  onChangeSearch,
  order,
  onToggleOrder,
  showTabs,
  activeTab,
  onChangeTab,
  children,
}: ContentsSectionProps) {
  return (
    <View className="gap-3">
      <Text className="text-lg font-bold text-neutral-900 dark:text-neutral-50">{title}</Text>
      {filters}
      <SearchSortBar
        placeholder={TEXTS.library.searchPlaceholder}
        search={search}
        onChangeSearch={onChangeSearch}
        order={order}
        onToggleOrder={onToggleOrder}
      />
      {showTabs ? (
        <Tabs
          tabs={[
            { value: "containers", label: TEXTS.detail.containersTitle },
            { value: "videos", label: TEXTS.detail.videosTitle },
          ]}
          value={activeTab}
          onChange={onChangeTab}
        />
      ) : null}
      {children}
    </View>
  );
}
