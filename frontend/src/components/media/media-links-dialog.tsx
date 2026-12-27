import { Modal, Pressable, ScrollView, Text, useWindowDimensions, View } from "react-native";
import { Icon } from "@/components/ui/icon";
import { TEXTS } from "@/config/texts";
import { useTheme } from "@/hooks/use-theme";
import type { MediaLinksDialogProps } from "@/interfaces";

export function MediaLinksDialog({
  visible,
  links,
  onOpen,
  onClose,
}: MediaLinksDialogProps) {
  const { height } = useWindowDimensions();
  const { accent, muted } = useTheme();

  return (
    <Modal
      visible={visible}
      transparent
      animationType="fade"
      onRequestClose={onClose}
      statusBarTranslucent
    >
      <View className="flex-1 items-center justify-center bg-black/50 p-4">
        <Pressable
          className="absolute bottom-0 left-0 right-0 top-0"
          onPress={onClose}
          accessible={false}
        />
        <View
          accessibilityViewIsModal
          style={{ maxHeight: Math.round(height * 0.75) }}
          className="w-full max-w-md gap-3 rounded-2xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-900"
        >
          <View className="flex-row items-center justify-between gap-3">
            <Text className="flex-1 text-lg font-bold text-neutral-900 dark:text-neutral-50">
              {TEXTS.detail.linksDialogTitle}
            </Text>
            <Pressable
              onPress={onClose}
              accessibilityRole="button"
              accessibilityLabel={TEXTS.detail.linksDialogCloseA11y}
              className="h-9 w-9 items-center justify-center rounded-full active:bg-neutral-100 dark:active:bg-neutral-800"
            >
              <Icon name="x" size={20} color={muted} />
            </Pressable>
          </View>
          <ScrollView
            style={{ flexShrink: 1 }}
            showsVerticalScrollIndicator={false}
            contentContainerClassName="gap-1"
          >
            {links.map((link) => (
              <Pressable
                key={link}
                accessibilityRole="link"
                accessibilityLabel={link}
                onPress={() => onOpen(link)}
                className="flex-row items-center gap-3 rounded-lg px-3 py-2.5 active:bg-neutral-100 dark:active:bg-neutral-800"
              >
                <Icon name="link" size={18} color={accent} />
                <Text numberOfLines={2} className="flex-1 text-sm text-accent">
                  {link}
                </Text>
              </Pressable>
            ))}
          </ScrollView>
        </View>
      </View>
    </Modal>
  );
}
