export const DEFAULT_API_URL = (
  process.env.EXPO_PUBLIC_API_URL ?? "http://127.0.0.1:8081"
).replace(/\/+$/, "");

export const RELEASES_URL =
  process.env.EXPO_PUBLIC_RELEASES_URL ??
  "https://github.com/niba291/self-hosting-media/releases/latest";

const URL_PATTERN = /^https?:\/\/[^\s/?#]+(?:\/[^\s?#]*)?$/i;

let currentApiUrl = DEFAULT_API_URL;

export function normalizeApiUrl(raw: string): string | null {
  const trimmed = raw.trim();
  if (trimmed.length === 0) {
    return null;
  }
  const withScheme = /^[a-z][a-z0-9+.-]*:\/\//i.test(trimmed) ? trimmed : `http://${trimmed}`;
  if (!URL_PATTERN.test(withScheme)) {
    return null;
  }
  return withScheme.replace(/\/+$/, "");
}

export function setApiUrl(raw: string): string | null {
  const normalized = normalizeApiUrl(raw);
  if (normalized === null) {
    return null;
  }
  currentApiUrl = normalized;
  return normalized;
}

export function getApiUrl(): string {
  return currentApiUrl;
}
