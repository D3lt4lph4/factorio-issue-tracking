// The words saying why no line holds a work item of the ore.
import type { NoLineReason } from "../api/generated/NoLineReason";
import { NoLineReasonKind } from "../api/servedList/NoLineReasonKind";

export function noLineReasonSentence(noLineReason: NoLineReason): string {
  switch (noLineReason.kind) {
    case NoLineReasonKind.NoMainLabel:
      return "Carries no main label.";
    case NoLineReasonKind.MainLabelsWithoutPriority:
      return `Carries the main labels ${writtenTogether(noLineReason.main_labels)}, and the priority list does not decide between them.`;
    case NoLineReasonKind.NotTakenByLinesOfMainLabel:
      return `No line of the main label ${noLineReason.main_label} takes it.`;
  }
}

/** "a, b and c" */
function writtenTogether(mainLabels: string[]): string {
  return `${mainLabels.slice(0, -1).join(", ")} and ${mainLabels.at(-1)}`;
}
