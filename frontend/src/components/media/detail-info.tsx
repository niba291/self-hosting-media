import { Text, View } from "react-native";
import { Card } from "@/components/ui/card";
import { SectionTitle } from "@/components/ui/section-title";
import { DetailMetadata } from "@/components/media/detail-metadata";
import { DetailProgress } from "@/components/media/detail-progress";
import { DetailSynopsis } from "@/components/media/detail-synopsis";
import { TEXTS } from "@/config/texts";
import type { DetailInfoProps } from "@/interfaces";
import { clampProgress } from "@/utils/media";

export function DetailInfo({
  detail,
  saveError,
  showUnavailable,
  onOpenParent,
}: DetailInfoProps) {
  const progress = clampProgress(detail.progressPct);

  return (
    <>
      <View className="-mt-2 gap-2">
        <DetailMetadata detail={detail} saveError={saveError} onOpenParent={onOpenParent} />
        <DetailProgress progress={progress} />
      </View>

      {showUnavailable ? (
        <Card className="gap-1">
          <SectionTitle>{TEXTS.common.unavailable}</SectionTitle>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            {TEXTS.detail.unavailableDescription}
          </Text>
        </Card>
      ) : null}

      <DetailSynopsis description={detail.description} />
    </>
  );
}
