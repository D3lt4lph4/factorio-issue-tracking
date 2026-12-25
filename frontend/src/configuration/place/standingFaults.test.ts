import { describe, expect, it } from "vitest";
import type { PlacedFault } from "../../api/generated/PlacedFault";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { standingFaults } from "./standingFaults";

const placedFaultOfPlaces: PlacedFault = { message: "too few", place: ["lines", "development", "steps", 0, "places"] };
const foundFaults = { placedFaults: [placedFaultOfPlaces], checkedWrittenFloorConfiguration: twoFactoryConfiguration() };

describe("a fault found by a save", () => {
  it("stands while its field holds what was checked", () => {
    const editedWrittenFloorConfiguration = twoFactoryConfiguration();
    editedWrittenFloorConfiguration.lines.development!.name = "Dev";
    expect(standingFaults(foundFaults, editedWrittenFloorConfiguration)).toEqual([placedFaultOfPlaces]);
  });

  it("is dropped once its field is changed", () => {
    const editedWrittenFloorConfiguration = twoFactoryConfiguration();
    editedWrittenFloorConfiguration.lines.development!.steps[0]!.places = 1;
    expect(standingFaults(foundFaults, editedWrittenFloorConfiguration)).toEqual([]);
  });

  it("is dropped with the line it was in", () => {
    const keyFaults = { ...foundFaults, placedFaults: [{ message: "whole number", place: ["lines", "bugs", "key"] }] };
    const editedWrittenFloorConfiguration = twoFactoryConfiguration();
    delete editedWrittenFloorConfiguration.lines.bugs;
    expect(standingFaults(keyFaults, editedWrittenFloorConfiguration)).toEqual([]);
  });
});
