import type { ClassValue } from "@/interfaces";

export function cn(...classes: ClassValue[]): string {
  return classes
    .filter((value): value is string => typeof value === "string" && value.trim().length > 0)
    .join(" ");
}
