// The client of GET /api/floor-plan, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { FloorConfiguration } from "./generated/FloorConfiguration";
import { HttpMethod } from "./HttpMethod";

/** The configuration in force once it has passed the checks, as the page draws it. */
export function fetchFloorPlan(): Promise<FloorConfiguration> {
  return askBackEnd(HttpMethod.GET, "/api/floor-plan");
}
