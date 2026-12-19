import type { ReactNode } from "react";
import type { PressableProps, ViewProps } from "react-native";
import type { ICON_PATHS } from "@/components/ui/icons-data";

export type ClassValue = string | false | null | undefined;

export type IconName = keyof typeof ICON_PATHS;

export interface IconProps {
  name: IconName;
  size?: number;
  color?: string;
}

export interface BadgeProps {
  label: string;
}

export interface LoadingProps {
  message?: string;
  className?: string;
}

export type ButtonVariant = "primary" | "secondary" | "ghost";
export type ButtonSize = "sm" | "md";

export interface ButtonProps extends Omit<PressableProps, "children"> {
  children: ReactNode;
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
}

export type CardProps = ViewProps;

export interface ProgressBarProps {
  progressPct: number;
  trackClassName: string;
  fillClassName?: string;
}

export interface EmptyStateProps {
  title: string;
  description?: string;
  action?: ReactNode;
  className?: string;
}

export interface ChipProps extends Omit<PressableProps, "children"> {
  label: string;
  selected?: boolean;
}

export interface TabItem<T extends string = string> {
  value: T;
  label: string;
}

export interface TabsProps<T extends string = string> {
  tabs: TabItem<T>[];
  value: T;
  onChange: (value: T) => void;
  className?: string;
}

export interface SectionTitleProps {
  children: ReactNode;
  className?: string;
}

export interface InfoRowProps {
  label: string;
  value: string;
}

export interface RetryActionsProps {
  onRetry: () => void;
  retryLoading?: boolean;
  onBack?: () => void;
  retryVariant?: ButtonVariant;
  size?: ButtonSize;
}

export type ErrorStateVariant = "empty" | "inline";

export interface ErrorStateProps {
  title: string;
  description: string;
  onRetry: () => void;
  retryLoading?: boolean;
  onBack?: () => void;
  variant?: ErrorStateVariant;
  className?: string;
}

export type OverlayBadgeTone = "dark" | "blue";
export type OverlayBadgeShape = "rounded" | "pill";
export type OverlayBadgeSize = "sm" | "md";

export interface OverlayBadgeProps {
  label: string;
  tone?: OverlayBadgeTone;
  shape?: OverlayBadgeShape;
  size?: OverlayBadgeSize;
  className?: string;
}

export type UnavailableOverlaySize = "sm" | "md";

export interface UnavailableOverlayProps {
  label: string;
  dim?: boolean;
  size?: UnavailableOverlaySize;
  className?: string;
}
