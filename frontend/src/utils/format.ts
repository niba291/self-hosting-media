function isUsableNumber(value: number | null | undefined): value is number {
  return typeof value === "number" && Number.isFinite(value) && value >= 0;
}

export function formatDuration(seconds: number | null | undefined): string {
  if (!isUsableNumber(seconds)) {
    return "—";
  }
  const total = Math.round(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const secs = total % 60;
  if (hours > 0) {
    return minutes > 0 ? `${hours}h ${minutes}m` : `${hours}h`;
  }
  if (minutes > 0) {
    return `${minutes}m`;
  }
  return `${secs}s`;
}

export function formatYear(year: number | null | undefined): string {
  if (typeof year !== "number" || !Number.isFinite(year)) {
    return "—";
  }
  return String(Math.trunc(year));
}
