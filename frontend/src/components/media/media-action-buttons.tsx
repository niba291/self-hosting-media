import { ActivityIndicator, Pressable, Text, View } from "react-native";
import { Icon, type IconName } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import type { WatchStatePatch, WatchStatus } from "@/utils/api";

export interface MediaActionButtonsProps {
  status: WatchStatus;
  favorite: boolean;
  pendingAction: string | null;
  disabled?: boolean;
  onPatch: (action: string, body: WatchStatePatch) => void;
  layout?: "vertical" | "horizontal";
  showLabels?: boolean;
}

interface ActionButtonConfig {
  action: string;
  active: boolean;
  label: string;
  icon: IconName;
  color: string;
  activeClassName: string;
  body: WatchStatePatch;
}

export function MediaActionButtons({
  status,
  favorite,
  pendingAction,
  disabled = false,
  onPatch,
  layout = "vertical",
  showLabels = false,
}: MediaActionButtonsProps) {
  const actions: ActionButtonConfig[] = [
    {
      action: "watch-status",
      active: status === "watched",
      label: status === "watched" ? TEXTS.detail.unmarkSeen : TEXTS.detail.markSeen,
      icon: "check",
      color: status === "watched" ? "#2563eb" : "#737373",
      activeClassName: "border-blue-600 bg-blue-600/10 backdrop-blur-sm",
      body: { status: status === "watched" ? "none" : "watched" },
    },
    {
      action: "favorite",
      active: favorite,
      label: favorite ? TEXTS.detail.favoriteRemove : TEXTS.detail.favoriteAdd,
      icon: favorite ? "heart" : "heart-outline",
      color: favorite ? "#dc2626" : "#737373",
      activeClassName: "border-red-600 bg-red-600/10 backdrop-blur-sm",
      body: { favorite: !favorite },
    },
    {
      action: "dropped",
      active: status === "dropped",
      label: status === "dropped" ? TEXTS.detail.droppedRemove : TEXTS.detail.droppedAdd,
      icon: status === "dropped" ? "eye" : "eye-outline",
      color: status === "dropped" ? "#d97706" : "#737373",
      activeClassName: "border-amber-600 bg-amber-600/10 backdrop-blur-sm",
      body: { status: status === "dropped" ? "none" : "dropped" },
    },
  ];

  return (
    <View className={layout === "vertical" ? "flex-col items-center gap-2" : "flex-row flex-wrap gap-2"}>
      {actions.map((item) => {
        const isLoading = pendingAction === item.action;
        const label = item.label;
        const buttonClassName = showLabels
          ? `flex-row items-center gap-1.5 rounded-lg border px-3 py-2 active:opacity-80 ${
              item.active
                ? item.activeClassName
                : "border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900"
            }`
          : `h-10 w-10 items-center justify-center rounded-full border active:opacity-80 ${
              item.active
                ? item.activeClassName
                : "border-white/40 bg-white/60 backdrop-blur-sm dark:border-white/20 dark:bg-neutral-900/60"
            }`;

        return (
          <Pressable
            key={item.action}
            accessibilityRole="button"
            accessibilityLabel={label}
            accessibilityState={{ disabled, selected: item.active }}
            disabled={disabled}
            onPress={() => onPatch(item.action, item.body)}
            className={buttonClassName}
            style={{ opacity: disabled ? 0.5 : 1 }}
          >
            {isLoading ? (
              <ActivityIndicator size="small" color={item.active ? item.color : "#737373"} />
            ) : (
              <Icon name={item.icon} size={showLabels ? 18 : 20} color={item.color} />
            )}
            {showLabels ? (
              <Text className="text-xs font-semibold text-neutral-900 dark:text-neutral-100">{label}</Text>
            ) : null}
          </Pressable>
        );
      })}
    </View>
  );
}
