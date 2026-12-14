import { View } from "react-native";
import { Chip } from "@/components/ui/chip";
import type { MediaKind } from "@/utils/api";

interface KindOption {
  label: string;
  value: MediaKind | undefined;
}

const KIND_OPTIONS: ReadonlyArray<KindOption> = [
  { label: "Todos", value: undefined },
  { label: "Películas", value: "movie" },
  { label: "Series", value: "series" },
  { label: "Anime", value: "anime" },
  { label: "Shorts", value: "short" },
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
