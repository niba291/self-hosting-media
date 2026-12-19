import { PlayerStatusScreen } from "@/components/player/player-status-screen";
import { RetryActions } from "@/components/ui/error-state";
import { TEXTS } from "@/config/texts";
import type {
  PlayerLoadErrorScreenProps,
  PlayerStatusBackScreenProps,
  PlayerUnavailableScreenProps,
} from "@/interfaces";
import { errorMessage } from "@/utils/errors";

export function PlayerInvalidLinkScreen({ onClose }: PlayerStatusBackScreenProps) {
  return (
    <PlayerStatusScreen
      title={TEXTS.detail.invalidLinkTitle}
      description={TEXTS.detail.invalidLinkDescription}
      onClose={onClose}
    />
  );
}

export function PlayerLoadErrorScreen({
  error,
  isFetching,
  onRetry,
  onClose,
}: PlayerLoadErrorScreenProps) {
  return (
    <PlayerStatusScreen
      title={TEXTS.detail.loadErrorTitle}
      description={errorMessage(error, TEXTS.common.backendUnavailable)}
      onClose={onClose}
      action={
        <RetryActions
          onRetry={onRetry}
          retryLoading={isFetching}
          onBack={onClose}
        />
      }
    />
  );
}

export function PlayerLoadingScreen({ onClose }: PlayerStatusBackScreenProps) {
  return <PlayerStatusScreen title={TEXTS.player.loadingVideo} loading onClose={onClose} />;
}

export function PlayerUnavailableScreen({ title, onClose }: PlayerUnavailableScreenProps) {
  return (
    <PlayerStatusScreen
      title={TEXTS.common.unavailable}
      description={`${title}. ${TEXTS.detail.unavailableDescription}`}
      onClose={onClose}
    />
  );
}
