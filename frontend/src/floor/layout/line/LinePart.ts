import type { NamedMembers } from "../../../namedMembers";

/** The part of a line a work item is on: in one of the places of its station, or waiting on the belt before it. */
export type LinePart = "station" | "belt";
export const LinePart: NamedMembers<LinePart> = {
  Station: "station",
  Belt: "belt",
};
