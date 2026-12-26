import type { WorkItemDeadlineStatus as ServedWorkItemDeadlineStatus } from "../generated/WorkItemDeadlineStatus";
import type { NamedMembers } from "../../namedMembers";

/** Where a work item stands against its deadline. */
export type WorkItemDeadlineStatus = ServedWorkItemDeadlineStatus;
export const WorkItemDeadlineStatus: NamedMembers<WorkItemDeadlineStatus> = {
  Late: "late",
  AtRisk: "at_risk",
  OnTrack: "on_track",
  NoDeadline: "no_deadline",
};
