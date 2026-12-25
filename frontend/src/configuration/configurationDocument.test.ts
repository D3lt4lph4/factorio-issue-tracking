import { expect, it } from "vitest";
import { configurationDocument } from "./configurationDocument";
import { twoFactoryConfiguration } from "./fixtures/twoFactoryConfiguration";

it("does not count a field emptied again as a change", () => {
  const writtenFloorConfiguration = twoFactoryConfiguration();
  writtenFloorConfiguration.lines.bugs!.category = undefined;
  expect(configurationDocument(writtenFloorConfiguration)).toBe(configurationDocument(twoFactoryConfiguration()));
});

it("counts another order of the lines as a change", () => {
  const writtenFloorConfiguration = twoFactoryConfiguration();
  const { bugs, ...otherLines } = writtenFloorConfiguration.lines;
  writtenFloorConfiguration.lines = { ...otherLines, bugs: bugs! };
  expect(configurationDocument(writtenFloorConfiguration)).not.toBe(configurationDocument(twoFactoryConfiguration()));
});
