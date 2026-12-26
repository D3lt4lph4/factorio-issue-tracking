import type { WorkItemWarning } from "../generated/WorkItemWarning";
import type { NamedMembers } from "../../namedMembers";

/** What is wrong with a work item. */
export type WorkItemWarningKind = WorkItemWarning["kind"];
export const WorkItemWarningKind: NamedMembers<WorkItemWarningKind> = {
  SeveralSteps: "several_steps",
  CheckFailed: "check_failed",
  NoMergeRequest: "no_merge_request",
  NoReviewer: "no_reviewer",
  NoDueDate: "no_due_date",
};
