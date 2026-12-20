import { router, useLocalSearchParams } from "expo-router";
import { useCallback } from "react";
import { MediaDetailScreen } from "@/components/media/media-detail-screen";
import { libraryDetailHref, parseMediaId } from "@/utils/media";

export default function LibraryDetailRoute() {
  const params = useLocalSearchParams<{ id: string | string[] }>();
  const numericId = parseMediaId(params.id);

  const handleBack = useCallback(() => {
    if (router.canGoBack()) {
      router.back();
      return;
    }
    router.replace("/library");
  }, []);

  return (
    <MediaDetailScreen
      key={numericId ?? "invalid"}
      numericId={numericId}
      contentPaddingBottom={120}
      onBack={handleBack}
      containerHref={libraryDetailHref}
    />
  );
}
