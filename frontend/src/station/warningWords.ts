// How a work item's warning reads.
import type { ItemWarning } from "../api/generated/ItemWarning";

export function warningWords(itemWarning: ItemWarning): string {
  switch (itemWarning.kind) {
    case "several_steps":
      return "On several steps at once";
    case "check_failed":
      return `Fails the check “${itemWarning.check}”`;
    case "no_merge_request":
      return "No merge request";
    case "no_reviewer":
      return `No reviewer on ${itemWarning.repository}`;
    case "no_due_date":
      return "No due date";
  }
}
