// How a work item's warning reads.
import type { WorkItemWarning } from "../api/generated/WorkItemWarning";

export function warningWords(workItemWarning: WorkItemWarning): string {
  switch (workItemWarning.kind) {
    case "several_steps":
      return "On several steps at once";
    case "check_failed":
      return `Fails the check “${workItemWarning.check}”`;
    case "no_merge_request":
      return "No merge request";
    case "no_reviewer":
      return `No reviewer on ${workItemWarning.repository}`;
    case "no_due_date":
      return "No due date";
  }
}
