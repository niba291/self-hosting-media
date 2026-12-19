import { Text, View } from "react-native";
import { Button } from "@/components/ui/button";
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
  externalError,
  onOpenParent,
  onOpenRating,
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

      {detail.ratingUrl ? (
        <View className="gap-2">
          <View className="flex-row flex-wrap gap-2">
            <Button variant="secondary" size="sm" onPress={onOpenRating}>
              {TEXTS.detail.viewExternalRating}
            </Button>
          </View>
          {externalError ? (
            <Text className="text-xs text-red-600 dark:text-red-400">{externalError}</Text>
          ) : null}
        </View>
      ) : null}
    </>
  );
}
