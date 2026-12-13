// The client of GET /api/floor, typed with the types generated from Rust. It must not contain anything about other routes.
import type { FloorSnapshot } from "./generated/FloorSnapshot";

export async function fetchFloor(): Promise<FloorSnapshot> {
  const response = await fetch("/api/floor");
  if (!response.ok) {
    throw new Error(`GET /api/floor answered ${response.status}`);
  }
  return (await response.json()) as FloorSnapshot;
}
