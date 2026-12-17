import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useAppPreferences } from "@/context/app-preferences";

const RECONNECT_DELAY_MS = 3000;

export function useImportEvents() {
  const queryClient = useQueryClient();
  const { serverUrl } = useAppPreferences();

  useEffect(() => {
    let mounted = true;
    let request: XMLHttpRequest | null = null;
    let reconnectTimer: ReturnType<typeof setTimeout> | null = null;
    let processedLength = 0;
    let pending = "";

    const handleEvent = (rawEvent: string) => {
      for (const line of rawEvent.split("\n")) {
        if (!line.startsWith("data:")) {
          continue;
        }
        try {
          const parsed = JSON.parse(line.slice("data:".length).trim()) as { runId?: unknown };
          if (typeof parsed.runId === "number") {
            void queryClient.invalidateQueries();
          }
        } catch {
          continue;
        }
      }
    };

    const handleProgress = () => {
      if (request === null) {
        return;
      }
      const text = request.responseText;
      pending += text.slice(processedLength);
      processedLength = text.length;
      let separatorIndex = pending.indexOf("\n\n");
      while (separatorIndex >= 0) {
        handleEvent(pending.slice(0, separatorIndex));
        pending = pending.slice(separatorIndex + 2);
        separatorIndex = pending.indexOf("\n\n");
      }
    };

    const scheduleReconnect = () => {
      if (!mounted || reconnectTimer !== null) {
        return;
      }
      reconnectTimer = setTimeout(() => {
        reconnectTimer = null;
        connect();
      }, RECONNECT_DELAY_MS);
    };

    function connect() {
      if (!mounted) {
        return;
      }
      const xhr = new XMLHttpRequest();
      request = xhr;
      processedLength = 0;
      pending = "";
      xhr.open("GET", `${serverUrl}/api/events`, true);
      xhr.setRequestHeader("Accept", "text/event-stream");
      xhr.onprogress = handleProgress;
      xhr.onerror = scheduleReconnect;
      xhr.onreadystatechange = () => {
        if (xhr.readyState === XMLHttpRequest.DONE && mounted) {
          scheduleReconnect();
        }
      };
      xhr.send(null);
    }

    connect();

    return () => {
      mounted = false;
      if (reconnectTimer !== null) {
        clearTimeout(reconnectTimer);
      }
      request?.abort();
      request = null;
    };
  }, [queryClient, serverUrl]);
}
