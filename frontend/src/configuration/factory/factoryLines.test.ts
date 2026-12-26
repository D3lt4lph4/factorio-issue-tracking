import { expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { factoryLines, linesWithoutFactory, type KeyedLine } from "./factoryLines";

it("lists the lines of a factory in the order written", (): void => {
  expect(factoryLines(twoFactoryConfiguration(), "Main").map(({ lineKey }: KeyedLine): string => lineKey)).toEqual(["bugs", "development"]);
});

it("finds the lines left in no factory when theirs is removed", (): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  writtenFloorConfiguration.factories.splice(1, 1);
  expect(linesWithoutFactory(writtenFloorConfiguration).map(({ lineKey }: KeyedLine): string => lineKey)).toEqual(["support"]);
});
