import type { NamedMembers } from "../../../namedMembers";
import type { CorridorSide } from "./CorridorSide";

/** Where in a corridor a run has its lane: along one of its sides, or in the middle between the lanes of both. */
export type LaneSide = CorridorSide | "middle";
export const LaneSide: NamedMembers<LaneSide> = {
  Before: "before",
  Middle: "middle",
  After: "after",
};
