import type { ComponentProps, RefAttributes } from "react";
import { Platform, TextInput } from "react-native";
import { cn } from "@/utils/cn";

export function Input({
  className,
  editable,
  ...props
}: ComponentProps<typeof TextInput> & RefAttributes<TextInput>) {
  return (
    <TextInput
      editable={editable}
      className={cn(
        "h-10 w-full min-w-0 rounded-md border border-neutral-300 bg-white px-3 py-1 text-base leading-5 text-neutral-900 shadow-sm shadow-black/5 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-100 sm:h-9",
        editable === false && "opacity-50",
        Platform.select({
          web: cn(
            "outline-none transition-[color,box-shadow] selection:bg-blue-600 selection:text-white placeholder:text-neutral-400 focus-visible:border-blue-500 focus-visible:ring-[3px] focus-visible:ring-blue-500/50 md:text-sm dark:placeholder:text-neutral-500",
            editable === false && "disabled:pointer-events-none disabled:cursor-not-allowed",
            "aria-invalid:border-red-500 aria-invalid:ring-red-500/20 dark:aria-invalid:ring-red-500/40",
          ),
          native: "placeholder:text-neutral-400",
        }),
        className,
      )}
      {...props}
    />
  );
}
