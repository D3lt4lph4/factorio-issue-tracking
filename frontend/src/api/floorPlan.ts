// The client of GET /api/floor-configuration?only=floor-plan, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { FloorPlan } from "./generated/FloorPlan";
import { HttpMethod } from "./HttpMethod";

/** The configuration in force once it has passed the checks, as the page draws it. */
export function fetchFloorPlan(): Promise<FloorPlan> {
  return askBackEnd(HttpMethod.GET, "/api/floor-configuration?only=floor-plan");
}
