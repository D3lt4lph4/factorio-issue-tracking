import { expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { Shipping } from "../../api/servedList/Shipping";
import type { FieldChoice } from "../field/fieldChoice";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { changeFedLine, feedsFieldChoices } from "./lineDestination";

it("lets a line feed only the other lines of its factory, or none", (): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
  const fieldChoices: FieldChoice[] = feedsFieldChoices(writtenFloorConfiguration, { lineKey: "bugs", writtenLine: writtenFloorConfiguration.lines.bugs! });
  expect(fieldChoices.map(({ writtenValue }: FieldChoice): string | undefined => writtenValue)).toEqual([undefined, "development"]);
});

it("takes the final state and the vehicle away from a line that feeds another", (): void => {
  const writtenSupportLine: WrittenLine = twoFactoryConfiguration().lines.support!;
  changeFedLine(writtenSupportLine, "development");
  expect(writtenSupportLine).toMatchObject({ feeds: "development", ends_at: undefined, ships_by: undefined });
});

it("keeps the vehicle of a line that still feeds no other", (): void => {
  const writtenSupportLine: WrittenLine = twoFactoryConfiguration().lines.support!;
  changeFedLine(writtenSupportLine, undefined);
  expect(writtenSupportLine.ships_by).toBe(Shipping.Train);
});
