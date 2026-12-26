import type { BeltState as ServedBeltState } from "../generated/BeltState";
import type { NamedMembers } from "../../namedMembers";

/** Whether the belt into a station moves. */
export type BeltState = ServedBeltState;
export const BeltState: NamedMembers<BeltState> = {
  Moving: "moving",
  Stopped: "stopped",
};
