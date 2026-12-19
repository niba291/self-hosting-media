import { Redirect, useLocalSearchParams } from "expo-router";
import { useColorScheme } from "nativewind";
import { ScrollView, View } from "react-native";
import { SafeAreaView, useSafeAreaInsets } from "react-native-safe-area-context";
import { DetailBackButton } from "@/components/media/detail-back-button";
import { DetailContents } from "@/components/media/detail-contents";
import { DetailHero } from "@/components/media/detail-hero";
import { DetailInfo } from "@/components/media/detail-info";
import { DetailErrorState, DetailInvalidState, DetailLoadingState } from "@/components/media/detail-states";
import { useMediaDetailContent } from "@/hooks/use-media-detail-content";
import type { MediaDetailContentProps } from "@/interfaces";
import { bannerUri, mediaHref, parseMediaId, posterUri } from "@/utils/media";

function MediaDetailContent({ numericId }: MediaDetailContentProps) {
  const content = useMediaDetailContent(numericId);
  const { colorScheme } = useColorScheme();
  const insets = useSafeAreaInsets();
  const isDark = colorScheme === "dark";
  const detailQuery = content.detailQuery;

  if (numericId === null) {
    return <DetailInvalidState onBack={content.goBack} />;
  }

  if (detailQuery.isPending) {
    return <DetailLoadingState onBack={content.goBack} />;
  }

  if (detailQuery.isError || !detailQuery.data) {
    return (
      <DetailErrorState
        error={detailQuery.error}
        isFetching={detailQuery.isFetching}
        onRetry={() => {
          void detailQuery.refetch();
        }}
        onBack={content.goBack}
      />
    );
  }

  const detail = detailQuery.data;

  if (!detail.isContainer) {
    return <Redirect href={mediaHref(detail)} />;
  }

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["bottom"]}>
      <ScrollView
        className="flex-1"
        contentContainerStyle={{ padding: 16, paddingBottom: 32, gap: 16 }}
        showsVerticalScrollIndicator={false}
      >
        <DetailHero
          detail={detail}
          bannerUri={bannerUri(detail)}
          posterUri={posterUri(detail)}
          isDark={isDark}
          topInset={insets.top}
          status={detail.watchState.status}
          favorite={detail.watchState.favorite}
          pendingAction={content.pendingAction}
          saving={content.patchMutation.isPending}
          playTarget={content.seriesPlayTarget}
          playLabel={content.seriesPlayLabel}
          onPatch={content.handlePatch}
          onPlay={content.openItem}
        />

        <DetailInfo
          detail={detail}
          saveError={content.patchMutation.isError}
          showUnavailable={content.seriesPlayTarget === null}
          externalError={content.externalError}
          onOpenParent={content.openContainer}
          onOpenRating={content.handleOpenRating}
        />

        <DetailContents
          seasons={content.seasons}
          activeSeason={content.activeSeason}
          episodeCount={detail.episodes.length}
          showContentTabs={content.showContentTabs}
          activeContentTab={content.activeContentTab}
          activeGroupEmpty={content.activeGroupEmpty}
          contentSearch={content.contentSearch}
          detailSort={content.detailSort}
          detailOrder={content.detailOrder}
          containerRows={content.containerRows}
          containerCardWidth={content.containerCardWidth}
          childVideos={content.childVideos}
          onSelectSeason={content.setSelectedSeason}
          onChangeSearch={content.setContentSearch}
          onChangeDetailSort={content.setDetailSort}
          onToggleDetailOrder={content.toggleDetailOrder}
          onChangeTab={content.setContentTab}
          onPressItem={content.openItem}
        />
      </ScrollView>
      <View pointerEvents="box-none" style={{ position: "absolute", left: 16, right: 16, top: insets.top + 8 }}>
        <DetailBackButton onPress={content.goBack} />
      </View>
    </SafeAreaView>
  );
}

export default function MediaDetailScreen() {
  const params = useLocalSearchParams<{ id: string | string[] }>();
  const numericId = parseMediaId(params.id);

  return <MediaDetailContent key={numericId ?? "invalid"} numericId={numericId} />;
}
