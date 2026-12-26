import { expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { newLine } from "../line/newLine";
import { standsInFactoryOfColumns } from "./factoryOfColumns";

it.each(["down", "up"])("takes a factory flowing %s for one of columns", (flows) => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  writtenFloorConfiguration.factories[1]!.flows = flows;
  expect(standsInFactoryOfColumns(writtenFloorConfiguration, newLine("Clients"))).toBe(true);
});

it.each([undefined, "right"])("takes a factory whose direction is written as %s for one of rows", (flows) => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  writtenFloorConfiguration.factories[1]!.flows = flows;
  expect(standsInFactoryOfColumns(writtenFloorConfiguration, newLine("Clients"))).toBe(false);
});

it("finds no column in a line whose factory is not listed", () => {
  expect(standsInFactoryOfColumns(twoFactoryConfiguration(), newLine("Gone"))).toBe(false);
});
