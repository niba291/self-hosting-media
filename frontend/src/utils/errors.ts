import { TEXTS } from "@/config/texts";
import { ApiError } from "@/utils/api";

export function errorMessage(error: unknown, fallback: string = TEXTS.common.unexpectedError): string {
  if (error instanceof ApiError && error.message.length > 0) {
    return error.message;
  }
  if (error instanceof Error && error.message.length > 0) {
    return error.message;
  }
  return fallback;
}
