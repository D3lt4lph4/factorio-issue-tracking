import { expect, it } from "vitest";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { feedsFieldChoices } from "./lineDestination";

it("lets a line feed only the other lines of its factory, or none", () => {
  const writtenFloorConfiguration = twoFactoryConfiguration();
  const fieldChoices = feedsFieldChoices(writtenFloorConfiguration, { lineKey: "bugs", writtenLine: writtenFloorConfiguration.lines.bugs! });
  expect(fieldChoices.map(({ writtenValue }) => writtenValue)).toEqual([undefined, "development"]);
});
