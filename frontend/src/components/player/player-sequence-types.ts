import type { ReactNode } from "react";

export interface PlayerSequenceHandle {
  setPage: (index: number, animated?: boolean) => void;
}

export interface PlayerSequenceItem {
  id: number;
}

export interface PlayerSequenceProps {
  items: readonly PlayerSequenceItem[];
  initialIndex: number;
  scrollEnabled: boolean;
  onIndexChange: (index: number) => void;
  renderPage: (index: number) => ReactNode;
}
