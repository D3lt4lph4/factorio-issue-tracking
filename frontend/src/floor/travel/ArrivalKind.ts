import type { NamedMembers } from "../../namedMembers";

/** What a travelling work item goes into. */
export type ArrivalKind = "station" | "released" | "exit";
export const ArrivalKind: NamedMembers<ArrivalKind> = {
  Station: "station",
  Released: "released",
  Exit: "exit",
};
