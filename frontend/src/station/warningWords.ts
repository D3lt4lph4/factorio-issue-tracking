// How a work item's warning reads.
import type { WorkItemWarning } from "../api/generated/WorkItemWarning";
import { WorkItemWarningKind } from "../api/servedList/WorkItemWarningKind";

export function warningWords(workItemWarning: WorkItemWarning): string {
  switch (workItemWarning.kind) {
    case WorkItemWarningKind.SeveralSteps:
      return "On several steps at once";
    case WorkItemWarningKind.CheckFailed:
      return `Fails the check “${workItemWarning.check_name}”`;
    case WorkItemWarningKind.NoMergeRequest:
      return "No merge request";
    case WorkItemWarningKind.NoReviewer:
      return `No reviewer on ${workItemWarning.repository}`;
    case WorkItemWarningKind.NoDueDate:
      return "No due date";
  }
}
