export const API_URL = (process.env.EXPO_PUBLIC_API_URL ?? "http://192.168.1.71:8080").replace(/\/+$/, "");

export function isConfigured(): boolean {
  return Boolean(process.env.EXPO_PUBLIC_API_URL);
}
