import type { NamedMembers } from "../../namedMembers";

/** What can be touched and selected on the floor. */
export type FloorHitKind = "station" | "storage" | "silo" | "spill" | "parked" | "ore";
export const FloorHitKind: NamedMembers<FloorHitKind> = {
  Station: "station",
  Storage: "storage",
  Silo: "silo",
  Spill: "spill",
  Parked: "parked",
  Ore: "ore",
};
