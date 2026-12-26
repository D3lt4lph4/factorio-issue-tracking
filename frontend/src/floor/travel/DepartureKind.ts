import type { NamedMembers } from "../../namedMembers";

/** What a travelling work item leaves. */
export type DepartureKind = "station" | "storage" | "line_start";
export const DepartureKind: NamedMembers<DepartureKind> = {
  Station: "station",
  Storage: "storage",
  LineStart: "line_start",
};
