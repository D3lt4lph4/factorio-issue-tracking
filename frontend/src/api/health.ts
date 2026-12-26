// The client of GET /api/health. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import { HttpMethod } from "./HttpMethod";

export interface Health {
  status: string;
}

export function fetchHealth(): Promise<Health> {
  return askBackEnd(HttpMethod.GET, "/api/health");
}
