import { describe, expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { unreadableFieldFaults } from "./unreadableFieldFaults";
import type { PlacedFault } from "../../api/generated/PlacedFault";

function faultyPlaces(writtenFloorConfiguration: WrittenFloorConfiguration): unknown[] {
  return unreadableFieldFaults(writtenFloorConfiguration).map(({ place }: PlacedFault): (string | number)[] => place);
}

describe("what the back end could not read", (): void => {
  it("is nothing in a sound configuration", (): void => {
    expect(faultyPlaces(twoFactoryConfiguration())).toEqual([]);
  });

  it("includes a number of places left empty", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.lines.bugs!.steps[0]!.place_count = Number.NaN;
    expect(faultyPlaces(writtenFloorConfiguration)).toEqual([["lines", "bugs", "steps", 0, "place_count"]]);
  });

  it("includes a number of expected days left empty", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.lines.bugs!.steps[0]!.expected_days = Number.NaN;
    expect(faultyPlaces(writtenFloorConfiguration)).toEqual([["lines", "bugs", "steps", 0, "expected_days"]]);
  });

  it("includes a capacity that is not whole", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.lines.development!.storage!.capacity = 1.5;
    expect(faultyPlaces(writtenFloorConfiguration)).toEqual([["lines", "development", "storage", "capacity"]]);
  });

  it("leaves a rule of the product, such as at least one place, to the back end", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.lines.bugs!.steps[0]!.place_count = 0;
    expect(faultyPlaces(writtenFloorConfiguration)).toEqual([]);
  });

  it("includes the key of a client that is a whole number", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.clients["10"] = { name: "Ten", label: "Ten", projects: [] };
    expect(faultyPlaces(writtenFloorConfiguration)).toEqual([["clients", "10", "key"]]);
  });
});
