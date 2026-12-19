import type { ReactNode } from "react";
import { View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { DetailBackButton } from "@/components/media/detail-back-button";
import { Button } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { Loading } from "@/components/ui/loading";
import { TEXTS } from "@/config/texts";
import { errorMessage } from "@/utils/errors";

interface DetailStateShellProps {
  onBack: () => void;
  children: ReactNode;
}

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

export interface DetailErrorStateProps {
  error: unknown;
  isFetching: boolean;
  onRetry: () => void;
  onBack: () => void;
}

export function DetailErrorState({ error, isFetching, onRetry, onBack }: DetailErrorStateProps) {
  return (
    <DetailStateShell onBack={onBack}>
      <EmptyState
        title={TEXTS.detail.loadErrorTitle}
        description={errorMessage(error, TEXTS.common.backendUnavailable)}
        action={
          <View className="flex-row gap-2">
            <Button onPress={onRetry} loading={isFetching} disabled={isFetching}>
              {TEXTS.common.retry}
            </Button>
            <Button variant="secondary" onPress={onBack}>
              {TEXTS.common.back}
            </Button>
          </View>
        }
      />
    </DetailStateShell>
  );
}
