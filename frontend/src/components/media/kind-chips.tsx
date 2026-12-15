import { View } from "react-native";
import { Chip } from "@/components/ui/chip";
import { TEXTS } from "@/config/texts";
import type { MediaKind } from "@/utils/api";

interface KindOption {
  label: string;
  value: MediaKind | undefined;
}

const KIND_OPTIONS: ReadonlyArray<KindOption> = [
  { label: TEXTS.library.kindAll, value: undefined },
  { label: TEXTS.library.kindMovies, value: "movie" },
  { label: TEXTS.library.kindSeries, value: "series" },
  { label: TEXTS.library.kindAnime, value: "anime" },
  { label: TEXTS.library.kindVideos, value: "video" },
  { label: TEXTS.library.kindShorts, value: "short" },
];

export interface KindChipsProps {
  value: MediaKind | undefined;
  onChange: (value: MediaKind | undefined) => void;
}

export function KindChips({ value, onChange }: KindChipsProps) {
  return (
    <View className="flex-row flex-wrap gap-2">
      {KIND_OPTIONS.map((option) => (
        <Chip
          key={option.label}
          label={option.label}
          selected={value === option.value}
          onPress={() => onChange(option.value)}
        />
      ))}
    </View>
  );
}
