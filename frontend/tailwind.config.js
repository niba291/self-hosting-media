/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./src/**/*.{js,jsx,ts,tsx}"],
  darkMode: "class",
  presets: [require("nativewind/preset")],
  theme: {
    extend: {
      colors: {
        primary: "#2563eb",
        "primary-foreground": "#ffffff",
        background: "#ffffff",
        foreground: "#171717",
        input: "#d4d4d4",
        ring: "#2563eb",
        border: "#e5e5e5",
        "muted-foreground": "#737373",
        destructive: "#dc2626",
        "destructive-foreground": "#ffffff",
      },
    },
  },
  plugins: [],
};
