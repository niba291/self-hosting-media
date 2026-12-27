import { useState } from "react";
import { openURL } from "expo-linking";
import { ActivityIndicator, Pressable, View } from "react-native";
import { MediaLinksDialog } from "@/components/media/media-links-dialog";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import type { AppTheme } from "@/context/app-theme";
import { useTheme } from "@/hooks/use-theme";
import type { ActionButtonConfig, IconName, MediaActionButtonsProps, WatchStatePatch, WatchStatus } from "@/interfaces";
import { cn } from "@/utils/cn";

type ActionColorKey = "watched" | "favorite" | "dropped";
type ActionOverlayKey = "watchedOverlay" | "favoriteOverlay" | "droppedOverlay";

interface ActionDef {
  action: string;
  isActive: (status: WatchStatus, favorite: boolean) => boolean;
  label: (active: boolean) => string;
  icon: (active: boolean) => IconName;
  activeColorKey: ActionColorKey;
  overlayColorKey: ActionOverlayKey;
  activeClassName: string;
  body: (active: boolean) => WatchStatePatch;
}

const ACTION_DEFS: readonly ActionDef[] = [
  {
    action: "watch-status",
    isActive: (status) => status === "watched",
    label: (active) => (active ? TEXTS.detail.unmarkSeen : TEXTS.detail.markSeen),
    icon: () => "check",
    activeColorKey: "watched",
    overlayColorKey: "watchedOverlay",
    activeClassName: "border-watched bg-watched-soft backdrop-blur-sm",
    body: (active) => ({ status: active ? "none" : "watched" }),
  },
  {
    action: "favorite",
    isActive: (_, favorite) => favorite,
    label: (active) => (active ? TEXTS.detail.favoriteRemove : TEXTS.detail.favoriteAdd),
    icon: (active) => (active ? "heart" : "heart-outline"),
    activeColorKey: "favorite",
    overlayColorKey: "favoriteOverlay",
    activeClassName: "border-red-600 bg-red-600/10 backdrop-blur-sm",
    body: (active) => ({ favorite: !active }),
  },
  {
    action: "dropped",
    isActive: (status) => status === "dropped",
    label: (active) => (active ? TEXTS.detail.droppedRemove : TEXTS.detail.droppedAdd),
    icon: (active) => (active ? "eye" : "eye-outline"),
    activeColorKey: "dropped",
    overlayColorKey: "droppedOverlay",
    activeClassName: "border-amber-600 bg-amber-600/10 backdrop-blur-sm",
    body: (active) => ({ status: active ? "none" : "dropped" }),
  },
];

function buildActions(status: WatchStatus, favorite: boolean, theme: AppTheme): ActionButtonConfig[] {
  return ACTION_DEFS.map((def) => {
    const active = def.isActive(status, favorite);
    return {
      action: def.action,
      active,
      label: def.label(active),
      icon: def.icon(active),
      color: active ? theme[def.activeColorKey] : theme.mutedIcon,
      overlayColor: theme[def.overlayColorKey],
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
  links = [],
  pendingAction,
  disabled = false,
  onPatch,
  layout = "vertical",
  variant = "default",
}: MediaActionButtonsProps) {
  const theme = useTheme();
  const actions = buildActions(status, favorite, theme);
  const isOverlay = variant === "overlay";
  const [linksVisible, setLinksVisible] = useState(false);

  const openLink = (url: string) => {
    setLinksVisible(false);
    void openURL(url).catch(() => {});
  };

  const handleLinksPress = () => {
    if (links.length === 1) {
      openLink(links[0]);
      return;
    }
    setLinksVisible(true);
  };

  const linkButtonClassName = isOverlay
    ? cn(OVERLAY_BASE, "bg-transparent")
    : cn(DEFAULT_BASE, DEFAULT_INACTIVE_CLASS);

  return (
    <>
      <View
        pointerEvents="box-none"
        className={layout === "vertical" ? "flex-col items-center gap-2" : "flex-row flex-wrap gap-2"}
      >
        {links.length > 0 ? (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={TEXTS.detail.linksButtonA11y(links.length)}
            onPress={handleLinksPress}
            className={linkButtonClassName}
          >
            <Icon name="link" size={20} color={isOverlay ? theme.white : theme.mutedIcon} />
          </Pressable>
        ) : null}
        {actions.map((item) => {
          const isLoading = pendingAction === item.action;
          const iconColor = isOverlay ? (item.active ? item.overlayColor : theme.white) : item.color;
          const loadingColor = isOverlay
            ? iconColor
            : item.active
              ? item.color
              : theme.mutedIcon;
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
      <MediaLinksDialog
        visible={linksVisible}
        links={links}
        onOpen={openLink}
        onClose={() => setLinksVisible(false)}
      />
    </>
  );
}
