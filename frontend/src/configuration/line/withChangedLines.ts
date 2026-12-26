import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";

/** Every line as `changedLine` makes it, under the same key and in the same order. */
export function withChangedLines(writtenFloorConfiguration: WrittenFloorConfiguration, changedLine: (writtenLine: WrittenLine) => WrittenLine): WrittenFloorConfiguration {
  const changedLines: (string | WrittenLine)[][] = Object.entries(writtenFloorConfiguration.lines).map(([lineKey, writtenLine]: [string, WrittenLine]): (string | WrittenLine)[] => [lineKey, changedLine(writtenLine)]);
  return { ...writtenFloorConfiguration, lines: Object.fromEntries(changedLines) };
}
