// How a work item's warning reads in the station and storage panels. No state here.
import type { ItemWarning } from "../api/generated/ItemWarning";

export function warningWords(warning: ItemWarning): string {
  switch (warning.kind) {
    case "several_steps":
      return "On several steps at once";
    case "check_failed":
      return `Fails the check “${warning.check}”`;
    case "no_merge_request":
      return "No merge request";
    case "no_reviewer":
      return `No reviewer on ${warning.repository}`;
    case "no_due_date":
      return "No due date";
    case "no_category":
      return `No ${warning.label} label`;
  }
}
