import { request, type RequestOptions } from "@/api/client";
import type { HealthResponse } from "@/api/types";

export function getHealth(options?: RequestOptions): Promise<HealthResponse> {
  return request<HealthResponse>("/api/health", options);
}
