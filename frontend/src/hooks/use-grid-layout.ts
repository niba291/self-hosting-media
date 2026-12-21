import { useContentWidth } from "@/hooks/use-content-width";
import type { GridLayoutOptions, UseGridLayoutResult } from "@/interfaces";

export function useGridLayout({ gap, padding, columnsForWidth }: GridLayoutOptions): UseGridLayoutResult {
  const width = useContentWidth();
  const columns = columnsForWidth(width);
  const cardWidth = Math.max(0, Math.floor((width - padding * 2 - gap * (columns - 1)) / columns));
  return {
    width,
    layout: { columns, cardWidth, gap, paddingHorizontal: padding },
  };
}
