import { ScrollView, Text, View } from "react-native";
import { SafeAreaView } from "react-native-safe-area-context";
import { Card } from "@/components/ui/card";
import { Chip } from "@/components/ui/chip";
import { EmptyState } from "@/components/ui/empty-state";

const FILTERS = ["Todos", "Películas", "Series", "Anime", "Shorts"];

export default function LibraryScreen() {
  return (
    <SafeAreaView className="flex-1 bg-neutral-50 dark:bg-neutral-950" edges={["top"]}>
      <ScrollView contentContainerClassName="gap-4 p-4">
        <View className="gap-1">
          <Text className="text-2xl font-bold text-neutral-900 dark:text-neutral-50">Biblioteca</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            Pantalla en construcción. Acá va a ir la grilla de posters con búsqueda, filtros y la fila de continuar
            viendo.
          </Text>
        </View>

        <View className="flex-row flex-wrap gap-2">
          {FILTERS.map((filter, index) => (
            <Chip key={filter} label={filter} selected={index === 0} />
          ))}
        </View>

        <Card className="gap-2">
          <Text className="text-base font-semibold text-neutral-900 dark:text-neutral-100">Próximamente</Text>
          <Text className="text-sm text-neutral-600 dark:text-neutral-400">
            Grilla adaptable de 2 a 5 columnas, buscador, filtros por tipo y etiquetas, y toggle de contenido NSFW.
          </Text>
        </Card>

        <EmptyState
          title="Todavía no hay contenido"
          description="Cuando conectes el backend y escanees la biblioteca desde Ajustes, tus películas y series van a aparecer acá."
        />
      </ScrollView>
    </SafeAreaView>
  );
}
