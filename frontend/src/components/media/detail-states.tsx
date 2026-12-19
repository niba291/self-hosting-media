import { View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { DetailBackButton } from "@/components/media/detail-back-button";
import { EmptyState } from "@/components/ui/empty-state";
import { ErrorState } from "@/components/ui/error-state";
import { Loading } from "@/components/ui/loading";
import { TEXTS } from "@/config/texts";
import type { DetailErrorStateProps, DetailStateShellProps } from "@/interfaces";
import { errorMessage } from "@/utils/errors";

function DetailStateShell({ onBack, children }: DetailStateShellProps) {
  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top", "bottom"]}>
      <View className="flex-1 gap-4 p-4">
        <DetailBackButton onPress={onBack} />
        {children}
      </View>
    </SafeAreaView>
  );
}

export function DetailInvalidState({ onBack }: { onBack: () => void }) {
  return (
    <DetailStateShell onBack={onBack}>
      <EmptyState title={TEXTS.detail.invalidLinkTitle} description={TEXTS.detail.invalidLinkDescription} />
    </DetailStateShell>
  );
}

export function DetailLoadingState({ onBack }: { onBack: () => void }) {
  return (
    <DetailStateShell onBack={onBack}>
      <View className="aspect-video w-full rounded-xl bg-neutral-200 dark:bg-neutral-800" />
      <Loading message={TEXTS.detail.loadingDetail} />
    </DetailStateShell>
  );
}


export function DetailErrorState({ error, isFetching, onRetry, onBack }: DetailErrorStateProps) {
  return (
    <DetailStateShell onBack={onBack}>
      <ErrorState
        title={TEXTS.detail.loadErrorTitle}
        description={errorMessage(error, TEXTS.common.backendUnavailable)}
        onRetry={onRetry}
        retryLoading={isFetching}
        onBack={onBack}
      />
    </DetailStateShell>
  );
}
