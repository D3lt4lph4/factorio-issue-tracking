import { expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../api/generated/WrittenFloorConfiguration";
import { configurationDocument } from "./configurationDocument";
import { twoFactoryConfiguration } from "./fixtures/twoFactoryConfiguration";

it("does not count a field emptied again as a change", (): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  writtenFloorConfiguration.lines.bugs!.group = undefined;
  expect(configurationDocument(writtenFloorConfiguration)).toBe(configurationDocument(twoFactoryConfiguration()));
});

it("counts another order of the lines as a change", (): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  const { bugs, ...otherLines }: WrittenFloorConfiguration["lines"] = writtenFloorConfiguration.lines;
  writtenFloorConfiguration.lines = { ...otherLines, bugs: bugs! };
  expect(configurationDocument(writtenFloorConfiguration)).not.toBe(configurationDocument(twoFactoryConfiguration()));
});
