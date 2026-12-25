import { expect, it } from "vitest";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { changeFedLine, feedsFieldChoices } from "./lineDestination";

it("lets a line feed only the other lines of its factory, or none", () => {
  const writtenFloorConfiguration = twoFactoryConfiguration();
  const fieldChoices = feedsFieldChoices(writtenFloorConfiguration, { lineKey: "bugs", writtenLine: writtenFloorConfiguration.lines.bugs! });
  expect(fieldChoices.map(({ writtenValue }) => writtenValue)).toEqual([undefined, "development"]);
});

it("takes the final state and the vehicle away from a line that feeds another", () => {
  const writtenSupportLine = twoFactoryConfiguration().lines.support!;
  changeFedLine(writtenSupportLine, "development");
  expect(writtenSupportLine).toMatchObject({ feeds: "development", ends_at: undefined, ships_by: undefined });
});

it("leaves the vehicle of a line that goes on feeding none", () => {
  const writtenSupportLine = twoFactoryConfiguration().lines.support!;
  changeFedLine(writtenSupportLine, undefined);
  expect(writtenSupportLine.ships_by).toBe("train");
});
