import { describe, expect, it } from "vitest";
import type { PlacedFault } from "../../api/generated/PlacedFault";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { type FoundFaults, standingFaults } from "./standingFaults";

const placedFaultOfPlaces: PlacedFault = { message: "too few", place: ["lines", "development", "steps", 0, "places"] };
const foundFaults: FoundFaults = { placedFaults: [placedFaultOfPlaces], checkedWrittenFloorConfiguration: twoFactoryConfiguration() };

describe("a fault found by a save", () => {
  it("stands while its field holds what was checked", () => {
    const editedWrittenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    editedWrittenFloorConfiguration.lines.development!.name = "Dev";
    expect(standingFaults(foundFaults, editedWrittenFloorConfiguration)).toEqual([placedFaultOfPlaces]);
  });

  it("is dropped once its field is changed", () => {
    const editedWrittenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    editedWrittenFloorConfiguration.lines.development!.steps[0]!.places = 1;
    expect(standingFaults(foundFaults, editedWrittenFloorConfiguration)).toEqual([]);
  });

  it("is dropped with the line it was in", () => {
    const keyFaults: FoundFaults = { ...foundFaults, placedFaults: [{ message: "whole number", place: ["lines", "bugs", "key"] }] };
    const editedWrittenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    delete editedWrittenFloorConfiguration.lines.bugs;
    expect(standingFaults(keyFaults, editedWrittenFloorConfiguration)).toEqual([]);
  });
});
