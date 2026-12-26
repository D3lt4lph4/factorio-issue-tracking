import { describe, expect, it } from "vitest";
import { CORRIDOR_BASE_WIDTH, EMPTY_ZONE_SIDE, TRACK_PITCH } from "../floorMeasures";
import { zoneNamed } from "../fixtures/factoriesInZones";
import type { Point, Size } from "../geometry";
import { type CorridorLaneCounts, type FactoryInZone, type ZoneGrid, factoryTopLeftPoint, layZoneGrid, NO_LANES } from "./zoneGrid";

function factoryIn(zoneName: string, size: Size = { width: 40, height: 20 }): FactoryInZone {
  return { zone: zoneNamed(zoneName), size };
}

/** Where each factory stands, in the order given. */
function placesOf(factoriesInZones: FactoryInZone[], corridorLaneCounts: CorridorLaneCounts = NO_LANES): Point[] {
  const zoneGrid: ZoneGrid = layZoneGrid(factoriesInZones, corridorLaneCounts);
  return factoriesInZones.map(({ zone }) => factoryTopLeftPoint(zone, zoneGrid));
}

describe("layZoneGrid", () => {
  it("stands a lone factory at the origin, however far its zone is", () => {
    expect(placesOf([factoryIn("C7")])).toEqual([{ x: 0, y: 0 }]);
  });

  it("makes a zone column as wide as its widest factory", () => {
    const [, , rightFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("A2", { width: 90, height: 20 }), factoryIn("B1")]);
    expect(rightFactoryPoint).toEqual({ x: 90 + CORRIDOR_BASE_WIDTH, y: 0 });
  });

  it("makes a zone row as tall as its tallest factory", () => {
    const [, , lowerFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("B1", { width: 40, height: 70 }), factoryIn("A2")]);
    expect(lowerFactoryPoint).toEqual({ x: 0, y: 70 + CORRIDOR_BASE_WIDTH });
  });

  it("starts every zone on a whole tile", () => {
    const [, rightFactoryPoint]: Point[] = placesOf([factoryIn("A1", { width: 40.25, height: 20 }), factoryIn("B1")]);
    expect(rightFactoryPoint!.x).toBe(41 + CORRIDOR_BASE_WIDTH);
  });

  it("stands a small factory at the top left of its zone", () => {
    const [, smallFactoryPoint]: Point[] = placesOf([factoryIn("A1", { width: 40, height: 80 }), factoryIn("B1"), factoryIn("B2", { width: 90, height: 20 })]);
    expect(smallFactoryPoint).toEqual({ x: 40 + CORRIDOR_BASE_WIDTH, y: 0 });
  });

  it("widens the corridor between two zones by the room of its lanes", () => {
    const [, rightFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("B1")], { uprightCorridors: [2, 3, 1], levelCorridors: [4, 4] });
    expect(rightFactoryPoint).toEqual({ x: 40 + CORRIDOR_BASE_WIDTH + 3 * TRACK_PITCH, y: 0 });
  });

  it("keeps the smallest side of a zone, between two corridors, for a column without any factory", () => {
    const [, rightFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("C1")]);
    expect(rightFactoryPoint!.x).toBe(40 + CORRIDOR_BASE_WIDTH + EMPTY_ZONE_SIDE + CORRIDOR_BASE_WIDTH);
  });
});
