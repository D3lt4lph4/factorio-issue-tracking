import type { LineDestination } from "../generated/LineDestination";
import type { NamedMembers } from "../../namedMembers";

/** Whether the work items leaving the last step of a line go to another line or are done. */
export type LineDestinationKind = LineDestination["kind"];
export const LineDestinationKind: NamedMembers<LineDestinationKind> = {
  Feeds: "feeds",
  EndsAt: "ends_at",
};
