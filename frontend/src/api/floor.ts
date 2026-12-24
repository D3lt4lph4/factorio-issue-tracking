// The client of GET /api/floor, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { FloorSnapshot } from "./generated/FloorSnapshot";

export function fetchFloor(): Promise<FloorSnapshot> {
  return askBackEnd("GET", "/api/floor");
}
