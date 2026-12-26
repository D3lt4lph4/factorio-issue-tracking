import type { SyncState } from "../generated/SyncState";
import type { NamedMembers } from "../../namedMembers";

/** How far a sync run is. */
export type SyncRunState = SyncState;
export const SyncRunState: NamedMembers<SyncRunState> = {
  Running: "running",
  Succeeded: "succeeded",
  Failed: "failed",
};
