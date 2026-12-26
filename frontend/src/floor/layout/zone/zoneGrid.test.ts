import { describe, expect, it } from "vitest";
import { CORRIDOR_BASE_WIDTH, EMPTY_ZONE_SIDE, TRACK_PITCH } from "../floorMeasures";
import { zoneNamed } from "../fixtures/factoriesInZones";
import type { Point, Size } from "../geometry";
import { type CorridorLaneCounts, type FactoryInZone, type ZoneGrid, factoryTopLeftPoint, layZoneGrid, NO_LANES } from "./zoneGrid";

const FACTORY_WIDTH: number = 40;
const FACTORY_HEIGHT: number = 20;
const WIDER_WIDTH: number = 90;
const TALLER_HEIGHT: number = 70;

/** A factory of the usual size in a zone, but for the side the test says. */
function factoryIn(zoneName: string, { width = FACTORY_WIDTH, height = FACTORY_HEIGHT }: Partial<Size> = {}): FactoryInZone {
  return { zone: zoneNamed(zoneName), size: { width, height } };
}

/** Where each factory stands, in the order given. */
function placesOf(factoriesInZones: FactoryInZone[], corridorLaneCounts: CorridorLaneCounts = NO_LANES): Point[] {
  const zoneGrid: ZoneGrid = layZoneGrid(factoriesInZones, corridorLaneCounts);
  return factoriesInZones.map(({ zone }: FactoryInZone): Point => factoryTopLeftPoint(zone, zoneGrid));
}

describe("layZoneGrid", (): void => {
  it("stands a lone factory at the origin, however far its zone is", (): void => {
    expect(placesOf([factoryIn("C7")])).toEqual([{ x: 0, y: 0 }]);
  });

  it("makes a zone column as wide as its widest factory", (): void => {
    const [, , rightFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("A2", { width: WIDER_WIDTH }), factoryIn("B1")]);
    expect(rightFactoryPoint).toEqual({ x: WIDER_WIDTH + CORRIDOR_BASE_WIDTH, y: 0 });
  });

  it("makes a zone row as tall as its tallest factory", (): void => {
    const [, , lowerFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("B1", { height: TALLER_HEIGHT }), factoryIn("A2")]);
    expect(lowerFactoryPoint).toEqual({ x: 0, y: TALLER_HEIGHT + CORRIDOR_BASE_WIDTH });
  });

  it("starts every zone on a whole tile", (): void => {
    const [, rightFactoryPoint]: Point[] = placesOf([factoryIn("A1", { width: FACTORY_WIDTH + 0.25 }), factoryIn("B1")]);
    expect(rightFactoryPoint!.x).toBe(FACTORY_WIDTH + 1 + CORRIDOR_BASE_WIDTH);
  });

  it("stands a small factory at the top left of its zone", (): void => {
    const [, smallFactoryPoint]: Point[] = placesOf([factoryIn("A1", { height: TALLER_HEIGHT }), factoryIn("B1"), factoryIn("B2", { width: WIDER_WIDTH })]);
    expect(smallFactoryPoint).toEqual({ x: FACTORY_WIDTH + CORRIDOR_BASE_WIDTH, y: 0 });
  });

  it("widens the corridor between two zones by the room of its lanes", (): void => {
    const LANE_COUNT_BETWEEN: number = 3;
    const [, rightFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("B1")], { uprightCorridors: [0, LANE_COUNT_BETWEEN, 0], levelCorridors: [0, 0] });
    expect(rightFactoryPoint).toEqual({ x: FACTORY_WIDTH + CORRIDOR_BASE_WIDTH + LANE_COUNT_BETWEEN * TRACK_PITCH, y: 0 });
  });

  it("keeps the smallest side of a zone, between two corridors, for a column without any factory", (): void => {
    const [, rightFactoryPoint]: Point[] = placesOf([factoryIn("A1"), factoryIn("C1")]);
    expect(rightFactoryPoint!.x).toBe(FACTORY_WIDTH + CORRIDOR_BASE_WIDTH + EMPTY_ZONE_SIDE + CORRIDOR_BASE_WIDTH);
  });
});
