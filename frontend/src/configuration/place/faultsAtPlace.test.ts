import { expect, it } from "vitest";
import type { PlacedFault } from "../../api/generated/PlacedFault";
import { faultsAtPlace, faultsWithinPlace, faultyLineKeys } from "./faultsAtPlace";

const placedFaultOfLine: PlacedFault = { message: "neither", place: ["lines", "bugs"] };
const placedFaultOfPlaces: PlacedFault = { message: "too few", place: ["lines", "bugs", "steps", 0, "places"] };
const placedFaultOfZone: PlacedFault = { message: "shared", place: ["factories", 1, "zone"] };
const placedFaults: PlacedFault[] = [placedFaultOfLine, placedFaultOfPlaces, placedFaultOfZone];

it("gives a thing only the faults of its own place", (): void => {
  expect(faultsAtPlace(placedFaults, ["lines", "bugs"])).toEqual([placedFaultOfLine]);
});

it("finds the faults of every part of a thing", (): void => {
  expect(faultsWithinPlace(placedFaults, ["lines", "bugs"])).toEqual([placedFaultOfLine, placedFaultOfPlaces]);
});

it("does not take a line for part of another whose key begins alike", (): void => {
  expect(faultsWithinPlace(placedFaults, ["lines", "bug"])).toEqual([]);
});

it("names the line of each fault found in a line", (): void => {
  expect(faultyLineKeys(placedFaults)).toEqual(["bugs", "bugs"]);
});
