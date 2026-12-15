import "@/global.css";

import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { Stack } from "expo-router";
import { StatusBar } from "expo-status-bar";

import { AppPreferencesProvider } from "@/context/app-preferences";
import { useImportEvents } from "@/hooks/use-import-events";
import { useState } from "react";

function ImportEventsWatcher() {
  useImportEvents();
  return null;
}

export default function RootLayout() {
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            staleTime: 30_000,
            retry: 1,
          },
        },
      }),
  );

  return (
    <QueryClientProvider client={queryClient}>
      <AppPreferencesProvider>
        <ImportEventsWatcher />
        <StatusBar style="auto" />
        <Stack screenOptions={{ headerShown: false }} />
      </AppPreferencesProvider>
    </QueryClientProvider>
  );
}
