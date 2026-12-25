import type { WrittenLine } from "../../api/generated/WrittenLine";

/** Changes how the line ships. Only a line shipping by train may say which way it flows or name a group: otherwise both are removed. */
export function changeLineShipping(writtenLine: WrittenLine, chosenShipping: string | undefined): void {
  writtenLine.ships_by = chosenShipping;
  if (chosenShipping !== "train") {
    writtenLine.flows = undefined;
    writtenLine.group = undefined;
  }
}
