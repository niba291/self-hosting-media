const BYTE_UNITS = ["B", "KB", "MB", "GB", "TB"] as const;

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

export function formatBytes(bytes: number | null | undefined): string {
  if (!isUsableNumber(bytes)) {
    return "—";
  }
  let value = bytes;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < BYTE_UNITS.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  if (unitIndex === 0) {
    return `${Math.round(value)} B`;
  }
  const decimals = value >= 100 ? 0 : 1;
  const formatted = value.toFixed(decimals).replace(".", ",");
  return `${formatted} ${BYTE_UNITS[unitIndex]}`;
}

export function formatYear(year: number | null | undefined): string {
  if (typeof year !== "number" || !Number.isFinite(year)) {
    return "—";
  }
  return String(Math.trunc(year));
}
