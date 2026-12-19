import { getApiUrl } from "@/config/env";
import { TEXTS } from "@/config/texts";

export interface RequestOptions {
  timeoutMs?: number;
  signal?: AbortSignal;
}

export class ApiError extends Error {
  readonly code: string;
  readonly status: number;

  constructor(message: string, code: string, status: number) {
    super(message);
    this.name = "ApiError";
    this.code = code;
    this.status = status;
  }
}

const DEFAULT_TIMEOUT_MS = 10_000;

type QueryScalar = string | number | boolean;
export type QueryValue = QueryScalar | null | undefined | readonly QueryScalar[];

export function buildQuery(params: Record<string, QueryValue>): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value === null || value === undefined || value === "") {
      continue;
    }
    if (Array.isArray(value)) {
      for (const item of value) {
        if (item === "") {
          continue;
        }
        search.append(key, String(item));
      }
      continue;
    }
    search.append(key, String(value));
  }
  const query = search.toString();
  return query.length > 0 ? `?${query}` : "";
}

function isErrorPayload(value: unknown): value is { error: string; message?: string } {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const candidate = value as { error?: unknown; message?: unknown };
  return typeof candidate.error === "string";
}

async function toApiError(response: Response): Promise<ApiError> {
  const fallbackMessage = TEXTS.api.httpError(response.status);
  let code = `http_${response.status}`;
  let message = fallbackMessage;
  try {
    const payload: unknown = await response.json();
    if (isErrorPayload(payload)) {
      code = payload.error;
      if (typeof payload.message === "string" && payload.message.length > 0) {
        message = payload.message;
      }
    }
  } catch {
    message = fallbackMessage;
  }
  return new ApiError(message, code, response.status);
}

interface RequestConfig extends RequestOptions {
  method?: "GET" | "POST" | "PATCH" | "PUT" | "DELETE";
  body?: unknown;
}

export async function request<T>(path: string, config: RequestConfig = {}): Promise<T> {
  const controller = new AbortController();
  const externalSignal = config.signal;
  let timedOut = false;
  const timeout = setTimeout(() => {
    timedOut = true;
    controller.abort();
  }, config.timeoutMs ?? DEFAULT_TIMEOUT_MS);
  const forwardAbort = () => controller.abort();
  externalSignal?.addEventListener("abort", forwardAbort);

  try {
    const headers: Record<string, string> = { Accept: "application/json" };
    const init: RequestInit = {
      method: config.method ?? "GET",
      headers,
      signal: controller.signal,
    };
    if (config.body !== undefined) {
      headers["Content-Type"] = "application/json";
      init.body = JSON.stringify(config.body);
    }
    const response = await fetch(`${getApiUrl()}${path}`, init);
    if (!response.ok) {
      throw await toApiError(response);
    }
    if (response.status === 204) {
      return undefined as T;
    }
    return (await response.json()) as T;
  } catch (error) {
    if (error instanceof ApiError) {
      throw error;
    }
    if (timedOut) {
      throw new ApiError(TEXTS.api.timeout, "timeout", 0);
    }
    if (externalSignal?.aborted) {
      throw new ApiError(TEXTS.api.aborted, "aborted", 0);
    }
    throw new ApiError(TEXTS.api.networkError, "network_error", 0);
  } finally {
    clearTimeout(timeout);
    externalSignal?.removeEventListener("abort", forwardAbort);
  }
}
