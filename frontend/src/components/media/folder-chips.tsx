import { ScrollView, Text, View } from "react-native";
import { Chip } from "@/components/ui/chip";
import { TEXTS } from "@/config/texts";
import type { LibraryFolder } from "@/utils/api";

export interface FolderChipsProps {
  folders: LibraryFolder[];
  selected: string | undefined;
  onSelect: (folder: string | undefined) => void;
}

function displayFolderName(folder: string): string {
  if (folder === "__root__") {
    return TEXTS.library.rootFolder;
  }
  if (folder.startsWith("folders/")) {
    return folder.slice("folders/".length);
  }
  return folder;
}

export function FolderChips({ folders, selected, onSelect }: FolderChipsProps) {
  const visible = folders.filter((item) => item.count > 0);

  if (visible.length === 0) {
    return null;
  }

  return (
    <View className="gap-1.5">
      <Text className="text-xs font-medium uppercase tracking-wide text-neutral-500 dark:text-neutral-400">
        {TEXTS.library.foldersLabel}
      </Text>
      <ScrollView horizontal showsHorizontalScrollIndicator={false} contentContainerStyle={{ gap: 8 }}>
        <Chip
          label={TEXTS.library.folderAll}
          selected={selected === undefined}
          onPress={() => onSelect(undefined)}
        />
        {visible.map((item) => (
          <Chip
            key={item.folder}
            label={`${displayFolderName(item.folder)} (${item.count})`}
            selected={selected === item.folder}
            onPress={() => onSelect(selected === item.folder ? undefined : item.folder)}
          />
        ))}
      </ScrollView>
    </View>
  );
}
