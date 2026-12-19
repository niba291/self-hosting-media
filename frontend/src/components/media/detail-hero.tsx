import { Pressable, View } from "react-native";
import { DetailBanner } from "@/components/media/detail-banner";
import { MediaActionButtons } from "@/components/media/media-action-buttons";
import { Icon } from "@/components/ui/icon";
import { COLORS } from "@/config/theme";
import type { DetailHeroProps } from "@/interfaces";

export function DetailHero({
  detail,
  bannerUri,
  posterUri,
  isDark,
  topInset,
  status,
  favorite,
  pendingAction,
  saving,
  playTarget,
  playLabel,
  onPatch,
  onPlay,
}: DetailHeroProps) {
  return (
    <View style={{ marginHorizontal: -16, marginTop: -16, position: "relative" }}>
      <DetailBanner
        key={`${detail.id}-${bannerUri ?? ""}-${posterUri ?? ""}`}
        bannerUri={bannerUri}
        fallbackUri={posterUri}
        title={detail.title}
        fadeColor={isDark ? "#0a0a0a" : "#fafafa"}
      />
      <View style={{ position: "absolute", right: 16, top: topInset + 8 }}>
        <MediaActionButtons
          status={status}
          favorite={favorite}
          pendingAction={pendingAction}
          disabled={saving}
          onPatch={onPatch}
        />
      </View>
      {playTarget ? (
        <View style={{ position: "absolute", right: 16, bottom: 16 }}>
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={playLabel}
            onPress={() => onPlay(playTarget)}
            className="size-18 items-center justify-center rounded-full bg-blue-600/85 backdrop-blur-sm shadow-lg shadow-black/30 active:opacity-80"
            style={{ paddingLeft: 2 }}
          >
            <Icon name="play" size={64} color={COLORS.white} />
          </Pressable>
        </View>
      ) : null}
    </View>
  );
}
