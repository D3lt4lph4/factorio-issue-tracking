import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { standsInFactory } from "./factoryLines";
import type { WrittenFactory } from "../../api/generated/WrittenFactory";

const FLOWS_OF_COLUMNS: string[] = [FactoryFlow.Down, FactoryFlow.Up];

/** Whether the factory the line names is one of columns; a line in no factory stands in none. */
export function standsInFactoryOfColumns(writtenFloorConfiguration: WrittenFloorConfiguration, writtenLine: WrittenLine): boolean {
  return writtenFloorConfiguration.factories.some(
    (writtenFactory: WrittenFactory): boolean => standsInFactory(writtenLine, writtenFactory.name) && FLOWS_OF_COLUMNS.includes(writtenFactory.flows ?? FactoryFlow.Right),
  );
}
