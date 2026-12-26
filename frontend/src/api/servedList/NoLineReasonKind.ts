import type { NoLineReason } from "../generated/NoLineReason";
import type { NamedMembers } from "../../namedMembers";

/** Why no line holds a work item of the ore. */
export type NoLineReasonKind = NoLineReason["kind"];
export const NoLineReasonKind: NamedMembers<NoLineReasonKind> = {
  NoMainLabel: "no_main_label",
  MainLabelsWithoutPriority: "main_labels_without_priority",
  NotTakenByLinesOfMainLabel: "not_taken_by_lines_of_main_label",
};
