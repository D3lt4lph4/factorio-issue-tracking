import type { WrittenLine } from "../../api/generated/WrittenLine";

/** Changes how the line ships. Only a column may name a group, and only a line shipping by train is a column: otherwise the group is removed. */
export function changeLineShipping(writtenLine: WrittenLine, chosenShipping: string | undefined): void {
  writtenLine.ships_by = chosenShipping;
  if (chosenShipping !== "train") {
    writtenLine.group = undefined;
  }
}
