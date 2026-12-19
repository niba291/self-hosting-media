import { getApiUrl } from "@/config/env";

export function absoluteMediaUrl(url: string | null | undefined): string | null {
  if (!url) {
    return null;
  }
  if (url.startsWith("http://") || url.startsWith("https://")) {
    return url;
  }
  const base = getApiUrl();
  return url.startsWith("/") ? `${base}${url}` : `${base}/${url}`;
}

export function mediaThumbnailUrl(id: number): string {
  return `${getApiUrl()}/api/media/${id}/thumbnail`;
}

export function mediaBannerUrl(id: number): string {
  return `${getApiUrl()}/api/media/${id}/banner`;
}

export function mediaStreamUrl(id: number): string {
  return `${getApiUrl()}/api/media/${id}/stream`;
}
