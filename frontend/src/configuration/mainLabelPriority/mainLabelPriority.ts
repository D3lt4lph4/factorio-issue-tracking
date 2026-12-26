// The priority between main labels as it is written: the main labels in the order in which they win.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";

/** The main labels of the written lines that are not in the list, each once, in the order of the lines. */
export function unlistedMainLabels(writtenFloorConfiguration: WrittenFloorConfiguration): string[] {
  const writtenMainLabels: string[] = Object.values(writtenFloorConfiguration.lines).flatMap((writtenLine: WrittenLine): string[] => {
    const mainLabel: string | undefined = writtenLine.main_label?.trim();
    return mainLabel ? [mainLabel] : [];
  });
  return [...new Set(writtenMainLabels)].filter((mainLabel: string): boolean => !writtenFloorConfiguration.main_label_priority.includes(mainLabel));
}

/** The list with the main label last: it wins over none of those listed. */
export function withAddedMainLabel(mainLabelPriority: string[], addedMainLabel: string): string[] {
  return [...mainLabelPriority, addedMainLabel];
}

export function withoutMainLabelAt(mainLabelPriority: string[], removedPosition: number): string[] {
  return mainLabelPriority.filter((_: string, listPosition: number): boolean => listPosition !== removedPosition);
}
