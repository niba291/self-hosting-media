import type { ThemeColorId } from "@/interfaces";

export const DEFAULT_THEME_COLOR: ThemeColorId = "blue";

export const THEME_COLOR_IDS: readonly ThemeColorId[] = [
  "blue",
  "violet",
  "green",
  "rose",
  "orange",
  "cyan",
];

type ColorShades = {
  400: string;
  500: string;
  600: string;
  700: string;
};

const PALETTES: Record<ThemeColorId, ColorShades> = {
  blue: {
    400: "#60a5fa",
    500: "#3b82f6",
    600: "#2563eb",
    700: "#1d4ed8",
  },
  violet: {
    400: "#a78bfa",
    500: "#8b5cf6",
    600: "#7c3aed",
    700: "#6d28d9",
  },
  green: {
    400: "#34d399",
    500: "#10b981",
    600: "#059669",
    700: "#047857",
  },
  rose: {
    400: "#fb7185",
    500: "#f43f5e",
    600: "#e11d48",
    700: "#be123c",
  },
  orange: {
    400: "#fb923c",
    500: "#f97316",
    600: "#ea580c",
    700: "#c2410c",
  },
  cyan: {
    400: "#22d3ee",
    500: "#06b6d4",
    600: "#0891b2",
    700: "#0e7490",
  },
};

export type ThemeVariableName =
  | "--primary"
  | "--primary-pressed"
  | "--primary-soft"
  | "--primary-soft-strong"
  | "--primary-overlay"
  | "--ring"
  | "--ring-soft"
  | "--accent"
  | "--active"
  | "--watched"
  | "--watched-soft"
  | "--watched-overlay";

export type ThemeVariables = Record<ThemeVariableName, string>;

function withAlpha(hex: string, opacity: number): string {
  const red = Number.parseInt(hex.slice(1, 3), 16);
  const green = Number.parseInt(hex.slice(3, 5), 16);
  const blue = Number.parseInt(hex.slice(5, 7), 16);
  return `rgba(${red}, ${green}, ${blue}, ${opacity})`;
}

export function isThemeColorId(value: unknown): value is ThemeColorId {
  return typeof value === "string" && (THEME_COLOR_IDS as readonly string[]).includes(value);
}

export function themeColorSwatch(id: ThemeColorId): string {
  return PALETTES[id][500];
}

export function themeVariablesFor(id: ThemeColorId, isDark: boolean): ThemeVariables {
  const shades = PALETTES[id];

  if (isDark) {
    return {
      "--primary": shades[500],
      "--primary-pressed": shades[400],
      "--primary-soft": withAlpha(shades[500], 0.16),
      "--primary-soft-strong": withAlpha(shades[500], 0.24),
      "--primary-overlay": withAlpha(shades[600], 0.88),
      "--ring": shades[500],
      "--ring-soft": withAlpha(shades[500], 0.5),
      "--accent": shades[500],
      "--active": shades[400],
      "--watched": shades[600],
      "--watched-soft": withAlpha(shades[600], 0.1),
      "--watched-overlay": shades[400],
    };
  }

  return {
    "--primary": shades[600],
    "--primary-pressed": shades[700],
    "--primary-soft": withAlpha(shades[600], 0.1),
    "--primary-soft-strong": withAlpha(shades[600], 0.16),
    "--primary-overlay": withAlpha(shades[600], 0.88),
    "--ring": shades[500],
    "--ring-soft": withAlpha(shades[500], 0.5),
    "--accent": shades[500],
    "--active": shades[600],
    "--watched": shades[600],
    "--watched-soft": withAlpha(shades[600], 0.1),
    "--watched-overlay": shades[400],
  };
}
