/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./src/**/*.{js,jsx,ts,tsx}"],
  darkMode: "class",
  presets: [require("nativewind/preset")],
  theme: {
    extend: {
      colors: {
        primary: "var(--primary)",
        "primary-foreground": "var(--primary-foreground)",
        "primary-pressed": "var(--primary-pressed)",
        "primary-soft": "var(--primary-soft)",
        "primary-soft-strong": "var(--primary-soft-strong)",
        "primary-overlay": "var(--primary-overlay)",
        accent: "var(--accent)",
        active: "var(--active)",
        watched: "var(--watched)",
        "watched-soft": "var(--watched-soft)",
        "watched-overlay": "var(--watched-overlay)",
        ring: "var(--ring)",
        "ring-soft": "var(--ring-soft)",
        background: "var(--background)",
        foreground: "var(--foreground)",
        input: "var(--input)",
        border: "var(--border)",
        "muted-foreground": "var(--muted-foreground)",
        destructive: "var(--destructive)",
        "destructive-foreground": "var(--destructive-foreground)",
      },
    },
  },
  plugins: [],
};
