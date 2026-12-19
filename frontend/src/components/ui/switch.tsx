import * as SwitchPrimitives from "@rn-primitives/switch";
import { Platform } from "react-native";
import { cn } from "@/utils/cn";

export function Switch({
  className,
  checked,
  disabled,
  ...props
}: React.ComponentProps<typeof SwitchPrimitives.Root>) {
  return (
    <SwitchPrimitives.Root
      checked={checked}
      disabled={disabled}
      className={cn(
        "flex h-[1.15rem] w-8 shrink-0 flex-row items-center rounded-full border border-transparent shadow-sm shadow-black/5",
        Platform.select({
          web: "peer inline-flex outline-none transition-all focus-visible:ring-[3px] focus-visible:ring-blue-500/50 disabled:cursor-not-allowed",
        }),
        checked ? "bg-blue-500" : "bg-neutral-300 dark:bg-neutral-700",
        disabled && "opacity-50",
        className,
      )}
      {...props}
    >
      <SwitchPrimitives.Thumb
        className={cn(
          "size-4 rounded-full bg-white shadow-sm shadow-black/5 transition-transform",
          Platform.select({
            web: "pointer-events-none block ring-0",
          }),
          checked ? "translate-x-3.5" : "translate-x-0",
        )}
      />
    </SwitchPrimitives.Root>
  );
}
