import type { ReactNode } from "react";
import { ActivityIndicator, Pressable, Text, type PressableProps } from "react-native";
import { cn } from "@/utils/cn";

export type ButtonVariant = "primary" | "secondary" | "ghost";
export type ButtonSize = "sm" | "md";

export interface ButtonProps extends Omit<PressableProps, "children"> {
  children: ReactNode;
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
}

const containerVariants: Record<ButtonVariant, string> = {
  primary:
    "border-blue-600 bg-blue-600 active:bg-blue-700 dark:border-blue-500 dark:bg-blue-500 dark:active:bg-blue-400",
  secondary:
    "border-neutral-300 bg-white active:bg-neutral-100 dark:border-neutral-700 dark:bg-neutral-900 dark:active:bg-neutral-800",
  ghost: "border-transparent bg-transparent active:bg-neutral-100 dark:active:bg-neutral-800",
};

const textVariants: Record<ButtonVariant, string> = {
  primary: "text-white",
  secondary: "text-neutral-900 dark:text-neutral-100",
  ghost: "text-neutral-700 dark:text-neutral-200",
};

const containerSizes: Record<ButtonSize, string> = {
  sm: "px-3 py-1.5",
  md: "px-4 py-2.5",
};

const textSizes: Record<ButtonSize, string> = {
  sm: "text-sm",
  md: "text-base",
};

export function Button({
  children,
  variant = "primary",
  size = "md",
  loading = false,
  disabled,
  className,
  onPress,
  ...props
}: ButtonProps) {
  const isDisabled = Boolean(disabled) || loading;

  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ disabled: isDisabled }}
      disabled={isDisabled}
      onPress={onPress}
      className={cn(
        "flex-row items-center justify-center gap-2 rounded-lg border",
        containerVariants[variant],
        containerSizes[size],
        isDisabled && "opacity-50",
        className,
      )}
      {...props}
    >
      {loading ? (
        <ActivityIndicator size="small" color={variant === "primary" ? "#ffffff" : "#737373"} />
      ) : null}
      {typeof children === "string" ? (
        <Text className={cn("font-semibold", textVariants[variant], textSizes[size])}>{children}</Text>
      ) : (
        children
      )}
    </Pressable>
  );
}
