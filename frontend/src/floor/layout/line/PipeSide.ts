import type { NamedMembers } from "../../../namedMembers";

/** The side of a parked tank its pipe leaves from. */
export type PipeSide = "left" | "right" | "top" | "bottom";
export const PipeSide: NamedMembers<PipeSide> = {
  Left: "left",
  Right: "right",
  Top: "top",
  Bottom: "bottom",
};
