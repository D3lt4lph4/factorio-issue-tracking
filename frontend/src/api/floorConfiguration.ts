// The client of GET /api/floor-configuration, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { FloorConfiguration } from "./generated/FloorConfiguration";

export function fetchFloorConfiguration(): Promise<FloorConfiguration> {
  return askBackEnd("GET", "/api/floor-configuration");
}
