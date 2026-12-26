import { describe, expect, it } from "vitest";
import type { Zone } from "../../../api/generated/Zone";
import { zoneNamed } from "../fixtures/factoriesInZones";
import { linkedFactoryPairs } from "./linkedFactoryPairs";

interface FactoryInNamedZone {
  zoneName: string;
  zone: Zone;
}

/** The pairs linked when a factory stands in each of the zones, each pair as the names of its two zones. */
function linkedZoneNames(zoneNames: string[]): string[] {
  const factories: FactoryInNamedZone[] = zoneNames.map((zoneName: string) => ({ zoneName, zone: zoneNamed(zoneName) }));
  return linkedFactoryPairs(factories).map(([factory, nextFactory]: [FactoryInNamedZone, FactoryInNamedZone]) => `${factory.zoneName}-${nextFactory.zoneName}`);
}

describe("linkedFactoryPairs", () => {
  it("links nothing on a floor of one factory", () => {
    expect(linkedZoneNames(["B2"])).toEqual([]);
  });

  it("links two factories, however far apart", () => {
    expect(linkedZoneNames(["A1", "D7"])).toEqual(["A1-D7"]);
  });

  it("links the factories of a line one after the other", () => {
    expect(linkedZoneNames(["A1", "B1", "C1", "D1"])).toEqual(["A1-B1", "B1-C1", "C1-D1"]);
  });

  it("links the two ends of an L only through its corner", () => {
    expect(linkedZoneNames(["A1", "B1", "B2"])).toEqual(["A1-B1", "B1-B2"]);
  });

  it("goes round a square without closing it", () => {
    expect(linkedZoneNames(["A1", "B1", "A2", "B2"])).toEqual(["A1-B1", "B1-B2", "B2-A2"]);
  });

  it("starts at the first factory of the top row, even when another one stands further left", () => {
    expect(linkedZoneNames(["A2", "B1", "C2"])).toEqual(["B1-A2", "A2-C2"]);
  });

  it("goes to the first in the order of the zones when two factories are equally close", () => {
    expect(linkedZoneNames(["B1", "A2", "C2", "B3"])).toEqual(["B1-A2", "A2-C2", "C2-B3"]);
  });

  it("counts the empty zones on the way, so that a far factory comes last", () => {
    expect(linkedZoneNames(["A1", "E1", "A2", "B3"])).toEqual(["A1-A2", "A2-B3", "B3-E1"]);
  });

  it("goes from the factory just reached, not from the nearest one of the chain", () => {
    expect(linkedZoneNames(["A1", "B1", "C1", "A3"])).toEqual(["A1-B1", "B1-C1", "C1-A3"]);
  });

  it("links the same factories in whatever order they are written", () => {
    expect(linkedZoneNames(["B2", "C3", "A2", "B1", "A1"])).toEqual(linkedZoneNames(["A1", "B1", "A2", "B2", "C3"]));
  });
});
