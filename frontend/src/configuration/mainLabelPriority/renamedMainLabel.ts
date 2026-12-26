import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";

export interface MainLabelRenaming {
  writtenLine: WrittenLine;
  /** Empty when the field was emptied. */
  newMainLabel: string;
}

/**
 * Gives the line its new main label, and its entry in the priority list follows. The entry stays when another line still has
 * the earlier main label, and when the field was emptied. The line is changed in place, so that its fields on the page stay.
 */
export function renameMainLabel(writtenFloorConfiguration: WrittenFloorConfiguration, { writtenLine, newMainLabel }: MainLabelRenaming): void {
  const earlierMainLabel: string | undefined = writtenLine.main_label?.trim();
  writtenLine.main_label = newMainLabel === "" ? undefined : newMainLabel;
  const isStillAMainLabel: boolean = Object.values(writtenFloorConfiguration.lines).some((otherWrittenLine: WrittenLine): boolean => otherWrittenLine.main_label?.trim() === earlierMainLabel);
  if (earlierMainLabel === undefined || newMainLabel === "" || isStillAMainLabel) {
    return;
  }
  writtenFloorConfiguration.main_label_priority = withRenamedEntry(writtenFloorConfiguration.main_label_priority, { earlierMainLabel, newMainLabel });
}

/** A new main label already listed keeps its own position: none is listed twice. */
function withRenamedEntry(mainLabelPriority: string[], { earlierMainLabel, newMainLabel }: { earlierMainLabel: string; newMainLabel: string }): string[] {
  if (mainLabelPriority.includes(newMainLabel)) {
    return mainLabelPriority.filter((mainLabel: string): boolean => mainLabel !== earlierMainLabel);
  }
  return mainLabelPriority.map((mainLabel: string): string => (mainLabel === earlierMainLabel ? newMainLabel : mainLabel));
}
