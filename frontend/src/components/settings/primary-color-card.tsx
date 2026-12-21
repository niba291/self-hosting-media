import { Pressable, Text, View } from "react-native";
import { Card } from "@/components/ui/card";
import { Icon } from "@/components/ui/icon";
import { SectionTitle } from "@/components/ui/section-title";
import { TEXTS } from "@/config/texts";
import { THEME_COLOR_IDS, themeColorSwatch } from "@/config/theme-colors";
import { useAppPreferences } from "@/context/app-preferences";
import { useTheme } from "@/hooks/use-theme";
import { cn } from "@/utils/cn";

export function PrimaryColorCard() {
  const { white } = useTheme();
  const { primaryColor, setPrimaryColor } = useAppPreferences();

  return (
    <Card className="gap-3">
      <SectionTitle>{TEXTS.settings.primaryColorSection}</SectionTitle>
      <Text className="text-xs text-neutral-600 dark:text-neutral-400">
        {TEXTS.settings.primaryColorDescription}
      </Text>
      <View className="flex-row flex-wrap gap-3">
        {THEME_COLOR_IDS.map((colorId) => {
          const selected = colorId === primaryColor;
          const label = TEXTS.settings.colorNames[colorId];

          return (
            <Pressable
              key={colorId}
              accessibilityRole="radio"
              accessibilityState={{ selected, checked: selected }}
              accessibilityLabel={TEXTS.settings.primaryColorA11y(label)}
              onPress={() => setPrimaryColor(colorId)}
              className={cn(
                "h-10 w-10 items-center justify-center rounded-full border-2 active:opacity-80",
                selected ? "border-neutral-900 dark:border-white" : "border-transparent",
              )}
              style={{ backgroundColor: themeColorSwatch(colorId) }}
            >
              {selected ? <Icon name="check" size={20} color={white} /> : null}
            </Pressable>
          );
        })}
      </View>
    </Card>
  );
}
