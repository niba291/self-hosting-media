import { useLocalSearchParams } from "expo-router";
import { useCallback } from "react";
import { MediaDetailScreen } from "@/components/media/media-detail-screen";
import { TAB_BAR_CLEARANCE } from "@/config/layout";
import { libraryDetailHref, parseMediaId } from "@/utils/media";
import { goBackOr } from "@/utils/navigation";

export default function LibraryDetailRoute() {
  const params = useLocalSearchParams<{ id: string | string[] }>();
  const numericId = parseMediaId(params.id);

  const handleBack = useCallback(() => goBackOr("/library"), []);

  return (
    <MediaDetailScreen
      key={numericId ?? "invalid"}
      numericId={numericId}
      contentPaddingBottom={TAB_BAR_CLEARANCE}
      onBack={handleBack}
      containerHref={libraryDetailHref}
    />
  );
}
