import { ActivityIndicator, Pressable, View } from "react-native";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { COLORS } from "@/config/theme";
import type { ActionButtonConfig, IconName, MediaActionButtonsProps, WatchStatePatch, WatchStatus } from "@/interfaces";
import { cn } from "@/utils/cn";

interface ActionDef {
  action: string;
  isActive: (status: WatchStatus, favorite: boolean) => boolean;
  label: (active: boolean) => string;
  icon: (active: boolean) => IconName;
  color: string;
  activeColor: string;
  overlayColor: string;
  activeClassName: string;
  body: (active: boolean) => WatchStatePatch;
}

const ACTION_DEFS: readonly ActionDef[] = [
  {
    action: "watch-status",
    isActive: (status) => status === "watched",
    label: (active) => (active ? TEXTS.detail.unmarkSeen : TEXTS.detail.markSeen),
    icon: () => "check",
    color: COLORS.muted,
    activeColor: "#2563eb",
    overlayColor: "#60a5fa",
    activeClassName: "border-blue-600 bg-blue-600/10 backdrop-blur-sm",
    body: (active) => ({ status: active ? "none" : "watched" }),
  },
  {
    action: "favorite",
    isActive: (_, favorite) => favorite,
    label: (active) => (active ? TEXTS.detail.favoriteRemove : TEXTS.detail.favoriteAdd),
    icon: (active) => (active ? "heart" : "heart-outline"),
    color: COLORS.muted,
    activeColor: "#dc2626",
    overlayColor: "#f87171",
    activeClassName: "border-red-600 bg-red-600/10 backdrop-blur-sm",
    body: (active) => ({ favorite: !active }),
  },
  {
    action: "dropped",
    isActive: (status) => status === "dropped",
    label: (active) => (active ? TEXTS.detail.droppedRemove : TEXTS.detail.droppedAdd),
    icon: (active) => (active ? "eye" : "eye-outline"),
    color: COLORS.muted,
    activeColor: "#d97706",
    overlayColor: "#fbbf24",
    activeClassName: "border-amber-600 bg-amber-600/10 backdrop-blur-sm",
    body: (active) => ({ status: active ? "none" : "dropped" }),
  },
];

function buildActions(status: WatchStatus, favorite: boolean): ActionButtonConfig[] {
  return ACTION_DEFS.map((def) => {
    const active = def.isActive(status, favorite);
    return {
      action: def.action,
      active,
      label: def.label(active),
      icon: def.icon(active),
      color: active ? def.activeColor : def.color,
      overlayColor: def.overlayColor,
      activeClassName: def.activeClassName,
      body: def.body(active),
    };
  });
}

const OVERLAY_BASE = "h-11 w-11 items-center justify-center rounded-full active:bg-white/15";
const DEFAULT_BASE = "h-10 w-10 items-center justify-center rounded-full border active:opacity-80";
const DEFAULT_INACTIVE_CLASS =
  "border-white/40 bg-white/60 backdrop-blur-sm dark:border-white/20 dark:bg-neutral-900/60";

export function MediaActionButtons({
  status,
  favorite,
  pendingAction,
  disabled = false,
  onPatch,
  layout = "vertical",
  variant = "default",
}: MediaActionButtonsProps) {
  const actions = buildActions(status, favorite);
  const isOverlay = variant === "overlay";

  return (
    <View className={layout === "vertical" ? "flex-col items-center gap-2" : "flex-row flex-wrap gap-2"}>
      {actions.map((item) => {
        const isLoading = pendingAction === item.action;
        const iconColor = isOverlay ? (item.active ? item.overlayColor : COLORS.white) : item.color;
        const loadingColor = isOverlay
          ? iconColor
          : item.active
            ? item.color
            : COLORS.muted;
        const buttonClassName = isOverlay
          ? cn(OVERLAY_BASE, item.active ? "bg-white/20" : "bg-transparent")
          : cn(DEFAULT_BASE, item.active ? item.activeClassName : DEFAULT_INACTIVE_CLASS);

        return (
          <Pressable
            key={item.action}
            accessibilityRole="button"
            accessibilityLabel={item.label}
            accessibilityState={{ disabled, selected: item.active }}
            disabled={disabled}
            onPress={() => onPatch(item.action, item.body)}
            className={buttonClassName}
            style={{ opacity: disabled ? 0.5 : 1 }}
          >
            {isLoading ? (
              <ActivityIndicator size="small" color={loadingColor} />
            ) : (
              <Icon name={item.icon} size={20} color={iconColor} />
            )}
          </Pressable>
        );
      })}
    </View>
  );
}
