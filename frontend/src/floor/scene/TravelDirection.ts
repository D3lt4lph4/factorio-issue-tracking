import type { NamedMembers } from "../../namedMembers";

/** Which way a train travels along the platforms of a factory of columns: they stand side by side, along a level track. */
export type TravelDirection = "right" | "left";
export const TravelDirection: NamedMembers<TravelDirection> = {
  Right: "right",
  Left: "left",
};
