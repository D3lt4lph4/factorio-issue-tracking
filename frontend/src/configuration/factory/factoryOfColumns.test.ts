import { expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { newLine } from "../line/newLine";
import { standsInFactoryOfColumns } from "./factoryOfColumns";
import type { ColumnFlow } from "../../floor/layout/ColumnFlow";

it.each([FactoryFlow.Down, FactoryFlow.Up])("takes a factory flowing %s for one of columns", (flows: ColumnFlow): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  writtenFloorConfiguration.factories[1]!.flows = flows;
  expect(standsInFactoryOfColumns(writtenFloorConfiguration, newLine("Clients"))).toBe(true);
});

it.each([undefined, FactoryFlow.Right])("takes a factory whose direction is written as %s for one of rows", (flows: FactoryFlow | undefined): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  writtenFloorConfiguration.factories[1]!.flows = flows;
  expect(standsInFactoryOfColumns(writtenFloorConfiguration, newLine("Clients"))).toBe(false);
});

it("finds no column in a line whose factory is not listed", (): void => {
  expect(standsInFactoryOfColumns(twoFactoryConfiguration(), newLine("Gone"))).toBe(false);
});
