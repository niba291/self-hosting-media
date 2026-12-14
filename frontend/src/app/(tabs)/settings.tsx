import Constants from "expo-constants";
import { ScrollView, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { API_URL, isConfigured } from "@/config/env";

export default function SettingsScreen() {
  const version = Constants.expoConfig?.version ?? "desconocida";

  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <ScrollView contentContainerClassName="gap-4 p-4">
        <View className="gap-1">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">Ajustes</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            Pantalla en construcción. Acá vas a poder revisar la conexión y disparar escaneos de la biblioteca.
          </Text>
        </View>

        <Card className="gap-3">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Servidor</Text>
          <Input
            label="URL del backend"
            value={API_URL}
            editable={false}
            hint={
              isConfigured()
                ? "Definida por la variable EXPO_PUBLIC_API_URL."
                : "Usando la URL por defecto. Configurá EXPO_PUBLIC_API_URL para cambiarla."
            }
          />
          <Button disabled>Escanear biblioteca</Button>
          <Button variant="secondary" disabled>
            Escaneo completo
          </Button>
        </Card>

        <Card className="gap-1">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Aplicación</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">Versión {version}</Text>
        </Card>
      </ScrollView>
    </SafeAreaView>
  );
}
