import { request } from "@/api/client";
import type { HealthResponse, RequestOptions } from "@/interfaces";

export function getHealth(options?: RequestOptions): Promise<HealthResponse> {
  return request<HealthResponse>("/api/health", options);
}
