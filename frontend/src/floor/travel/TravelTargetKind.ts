import type { NamedMembers } from "../../namedMembers";

/** What a travel over the floor ends at. */
export type TravelTargetKind = "spot" | "released" | "exit";
export const TravelTargetKind: NamedMembers<TravelTargetKind> = {
  Spot: "spot",
  Released: "released",
  Exit: "exit",
};
