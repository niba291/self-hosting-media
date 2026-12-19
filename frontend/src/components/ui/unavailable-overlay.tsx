import { Text, View } from "react-native";
import type { UnavailableOverlayProps } from "@/interfaces";
import { cn } from "@/utils/cn";

export function UnavailableOverlay({
  label,
  dim = true,
  size = "sm",
  className,
}: UnavailableOverlayProps) {
  return (
    <View
      pointerEvents="none"
      className={cn(
        "absolute bottom-0 left-0 right-0 top-0 items-center justify-center",
        dim && "bg-neutral-950/60",
        className,
      )}
    >
      <Text
        className={cn(
          "rounded-md bg-neutral-950/80 font-semibold text-white",
          size === "sm" ? "px-2 py-1 text-xs" : "px-3 py-1.5 text-sm",
        )}
      >
        {label}
      </Text>
    </View>
  );
}
