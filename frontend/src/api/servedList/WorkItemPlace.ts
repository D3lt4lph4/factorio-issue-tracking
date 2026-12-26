import type { WorkItemPlace as ServedWorkItemPlace } from "../generated/WorkItemPlace";
import type { NamedMembers } from "../../namedMembers";

/** Whether a work item has one of the places of its station or waits before it. */
export type WorkItemPlace = ServedWorkItemPlace;
export const WorkItemPlace: NamedMembers<WorkItemPlace> = {
  InWork: "in_work",
  Waiting: "waiting",
};
