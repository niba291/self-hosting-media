import type { ComponentRef, RefObject } from "react";
import type { MaterialTopTabBarProps } from "expo-router/js-top-tabs";
import type { View } from "react-native";
import type { SortOrder } from "./api";
import type { IconName } from "./ui";

export type ThemeColorId = "blue" | "violet" | "green" | "rose" | "orange" | "cyan";

export interface PlayerContentProps {
  numericId: number | null;
  source?: string;
  tag?: string;
  q?: string;
  order?: SortOrder;
}

export interface TabIconProps {
  name: IconName;
  color: string;
}

export type FloatingTabBarProps = MaterialTopTabBarProps & {
  blurTargetRef?: RefObject<ComponentRef<typeof View> | null>;
};

export type WebSidebarProps = MaterialTopTabBarProps;

export interface ViewableToken {
  index: number | null | undefined;
  isViewable: boolean;
}

export interface AppPreferencesValue {
  shuffleShorts: boolean;
  setShuffleShorts: (value: boolean) => void;
  excludedContainerIds: number[];
  setContainerVisible: (id: number, visible: boolean) => void;
  serverUrl: string;
  updateServerUrl: (rawUrl: string) => string | null;
  primaryColor: ThemeColorId;
  setPrimaryColor: (color: ThemeColorId) => void;
}

export interface TabSwipeValue {
  setShortsScrubbing: (scrubbing: boolean) => void;
}
