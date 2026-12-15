import { ScrollView, Text, View } from "react-native";
import { Chip } from "@/components/ui/chip";
import { TEXTS } from "@/config/texts";
import type { LibraryFolder } from "@/utils/api";

export interface FolderChipsProps {
  folders: LibraryFolder[];
  selected: string | undefined;
  onSelect: (folder: string | undefined) => void;
}

const FOLDER_LABELS: Record<string, string> = {
  series: "Series",
  anime: "Anime",
  peliculas: "Películas",
  pelicula: "Películas",
  movies: "Películas",
  movie: "Películas",
  shorts: "Shorts",
  short: "Shorts",
  videos: "Videos",
  video: "Videos",
  folders: "General",
  __root__: "Raíz",
};

function folderLabel(folder: string): string {
  const last = folder.split("/").filter((segment) => segment.length > 0).pop() ?? folder;
  const known = FOLDER_LABELS[last.toLowerCase()];
  if (known) {
    return known;
  }
  const pretty = last.replace(/[._-]+/g, " ").trim();
  return pretty.length > 0 ? `${pretty.charAt(0).toUpperCase()}${pretty.slice(1)}` : last;
}

export function FolderChips({ folders, selected, onSelect }: FolderChipsProps) {
  if (folders.length === 0) {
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
        {folders.map((entry) => (
          <Chip
            key={entry.folder}
            label={`${folderLabel(entry.folder)} (${entry.count})`}
            selected={selected === entry.folder}
            onPress={() => onSelect(selected === entry.folder ? undefined : entry.folder)}
          />
        ))}
      </ScrollView>
    </View>
  );
}
