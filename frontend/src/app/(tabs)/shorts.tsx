import { ScrollView, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { EmptyState } from "@/components/ui/empty-state";

export default function ShortsScreen() {
  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <ScrollView contentContainerClassName="gap-4 p-4">
        <View className="gap-1">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">Shorts</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            Pantalla en construcción. Acá va a ir el feed vertical a pantalla completa con reproducción automática.
          </Text>
        </View>

        <Card className="gap-2">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Próximamente</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            Autoplay al entrar en pantalla, precarga del siguiente short, barra de progreso, control de sonido y tap
            para pausar.
          </Text>
        </Card>

        <EmptyState
          title="No hay shorts para mostrar"
          description="Los videos cortos detectados durante el escaneo van a aparecer en este feed."
          action={
            <Button variant="secondary" size="sm" disabled>
              Reproducir
            </Button>
          }
        />
      </ScrollView>
    </SafeAreaView>
  );
}
