// Which lines stand in which factory, as written: a line names its factory.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import type { WrittenFactory } from "../../api/generated/WrittenFactory";

export interface KeyedLine {
  lineKey: string;
  writtenLine: WrittenLine;
}

/** The back end leaves out the spaces around both names. */
export function standsInFactory(writtenLine: WrittenLine, factoryName: string): boolean {
  return writtenLine.factory?.trim() === factoryName.trim();
}

/** The lines of a factory in the order written. */
export function factoryLines(writtenFloorConfiguration: WrittenFloorConfiguration, factoryName: string): KeyedLine[] {
  return keyedLines(writtenFloorConfiguration).filter(({ writtenLine }: KeyedLine): boolean => standsInFactory(writtenLine, factoryName));
}

/** The lines that name no factory, or one that is not listed. */
export function linesWithoutFactory(writtenFloorConfiguration: WrittenFloorConfiguration): KeyedLine[] {
  return keyedLines(writtenFloorConfiguration).filter(
    ({ writtenLine }: KeyedLine): boolean => !writtenFloorConfiguration.factories.some((writtenFactory: WrittenFactory): boolean => standsInFactory(writtenLine, writtenFactory.name)),
  );
}

export function keyedLines(writtenFloorConfiguration: WrittenFloorConfiguration): KeyedLine[] {
  return Object.entries(writtenFloorConfiguration.lines).map(([lineKey, writtenLine]: [string, WrittenLine]): KeyedLine => ({ lineKey, writtenLine }));
}
