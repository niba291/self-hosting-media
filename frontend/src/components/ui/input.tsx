import { Text, TextInput, View, type TextInputProps } from "react-native";
import { cn } from "@/utils/cn";

export interface InputProps extends TextInputProps {
  label?: string;
  hint?: string;
  containerClassName?: string;
}

export function Input({ label, hint, className, containerClassName, editable = true, ...props }: InputProps) {
  return (
    <View className={cn("gap-1.5", containerClassName)}>
      {label ? <Text className="text-sm font-medium text-neutral-700 dark:text-neutral-300">{label}</Text> : null}
      <TextInput
        editable={editable}
        placeholderTextColor="#a3a3a3"
        className={cn(
          "rounded-lg border border-neutral-300 bg-white px-3 py-2.5 text-base text-neutral-900 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-100",
          !editable && "opacity-60",
          className,
        )}
        {...props}
      />
      {hint ? <Text className="text-xs text-neutral-500 dark:text-neutral-400">{hint}</Text> : null}
    </View>
  );
}
