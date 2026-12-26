import type { NamedMembers } from "../../../namedMembers";

/** The two sides of a corridor: left (before) and right (after) of an upright one, above (before) and below (after) a level one. */
export type CorridorSide = "before" | "after";
export const CorridorSide: NamedMembers<CorridorSide> = {
  Before: "before",
  After: "after",
};
