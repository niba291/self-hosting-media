export const COLORS = {
  accent: "#3b82f6",
  muted: "#737373",
  white: "#ffffff",
} as const;

export const SURFACE = {
  light: {
    background: "#fafafa",
    muted: "#737373",
    active: "#2563eb",
  },
  dark: {
    background: "#0a0a0a",
    muted: "#a3a3a3",
    active: "#60a5fa",
  },
} as const;

export const TEXT_SHADOW = {
  textShadowColor: "rgba(0,0,0,0.6)",
  textShadowOffset: { width: 0, height: 1 },
  textShadowRadius: 4,
} as const;

export const SHORT_TEXT_SHADOW = {
  textShadowColor: "rgba(0, 0, 0, 0.65)",
  textShadowOffset: { width: 0, height: 1 },
  textShadowRadius: 4,
} as const;
