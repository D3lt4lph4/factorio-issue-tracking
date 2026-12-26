import type { StationState as ServedStationState } from "../generated/StationState";
import type { NamedMembers } from "../../namedMembers";

/** How a station is doing. */
export type StationState = ServedStationState;
export const StationState: NamedMembers<StationState> = {
  Bottleneck: "bottleneck",
  Blocked: "blocked",
  Starved: "starved",
  Idle: "idle",
  Running: "running",
};
