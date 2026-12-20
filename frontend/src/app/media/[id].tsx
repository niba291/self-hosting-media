import { useLocalSearchParams } from "expo-router";
import { MediaDetailScreen } from "@/components/media/media-detail-screen";
import { parseMediaId } from "@/utils/media";

export default function MediaDetailRoute() {
  const params = useLocalSearchParams<{ id: string | string[] }>();
  const numericId = parseMediaId(params.id);

  return <MediaDetailScreen key={numericId ?? "invalid"} numericId={numericId} />;
}
