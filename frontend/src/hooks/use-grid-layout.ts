import { useWindowDimensions } from "react-native";

export interface GridLayoutOptions {
  gap: number;
  padding: number;
  columnsForWidth: (width: number) => number;
}

export function useGridLayout({ gap, padding, columnsForWidth }: GridLayoutOptions) {
  const { width } = useWindowDimensions();
  const columns = columnsForWidth(width);
  const cardWidth = Math.max(0, Math.floor((width - padding * 2 - gap * (columns - 1)) / columns));
  return { width, columns, cardWidth };
}
