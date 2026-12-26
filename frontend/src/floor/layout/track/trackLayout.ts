// The closed tracks linking the factories: their corners on the floor, the stops of their trains and the platforms built for them in the yards.
import type { Point, Rect } from "../geometry";
import { factoryTopLeftPoint, type ZoneGrid } from "../zone/zoneGrid";
import type { CorridorRun } from "./corridor";
import { type Gate, gatesOfTrack, type TrackedFactory } from "./gate";
import type { FactoryLink } from "./trackOrder";
import { cornersBetweenGates, type TrackRoute } from "./trackRoute";
import type { WagonStop } from "./tracksInsideFactory";

/** Where the train of a track stands in one of its two factories. */
export interface TrackStop {
  factoryKey: string;
  /** On the centre line of the track, inside the factory: in the middle of the platforms it serves, or half-way along the factory where it serves none. */
  at: Point;
  /** One per platform of a factory of columns, left to right; empty where no line ships by train. */
  wagonStops: WagonStop[];
}

/** One closed track linking two factories: it passes through each of them by two gates in its walls and its train stops once in each. */
export interface TrackLayout {
  /** The keys of the two factories it links, the one the chain of factories reaches first before the other. */
  linkedFactoryKeys: [string, string];
  /** The corners of its centre line, in the order a train runs them; every side is level or upright, and the last corner joins the first. */
  corners: Point[];
  /** One per factory of `linkedFactoryKeys`, in the same order. */
  stops: [TrackStop, TrackStop];
}

/** The platform built for one track in the yard of a factory of rows. */
export interface YardPlatformLayout {
  factoryKey: string;
  rect: Rect;
}

/** `lanePositionOfRun` holds the centre line of the lane of every run of the route. */
export function layTrack({ factoryLink, corridorRunsOut, passesSecondBackwards, corridorRunsBack }: TrackRoute, lanePositionOfRun: Map<CorridorRun, number>, zoneGrid: ZoneGrid): TrackLayout {
  const { firstTrackedFactory, secondTrackedFactory, trackPositionInFirst, trackPositionInSecond }: FactoryLink = factoryLink;
  const [gateIntoFirst, gateOutOfFirst]: [Gate, Gate] = gatesOfTrack(firstTrackedFactory, trackPositionInFirst, zoneGrid);
  const gatesOfSecond: [Gate, Gate] = gatesOfTrack(secondTrackedFactory, trackPositionInSecond, zoneGrid);
  const [gateIntoSecond, gateOutOfSecond]: [Gate, Gate] = passesSecondBackwards ? [gatesOfSecond[1], gatesOfSecond[0]] : gatesOfSecond;
  const cornersAlong = (fromGate: Gate, corridorRuns: CorridorRun[], toGate: Gate): Point[] =>
    cornersBetweenGates({ fromGate, toGate }, corridorRuns, (corridorRun: CorridorRun): number => lanePositionOfRun.get(corridorRun)!);
  return {
    linkedFactoryKeys: [firstTrackedFactory.factoryKey, secondTrackedFactory.factoryKey],
    corners: turningCorners([...cornersAlong(gateOutOfFirst, corridorRunsOut, gateIntoSecond), ...cornersAlong(gateOutOfSecond, corridorRunsBack, gateIntoFirst)]),
    stops: [layStop(firstTrackedFactory, trackPositionInFirst, zoneGrid), layStop(secondTrackedFactory, trackPositionInSecond, zoneGrid)],
  };
}

function layStop({ factoryKey, zone, tracksInsideFactory }: TrackedFactory, trackPosition: number, zoneGrid: ZoneGrid): TrackStop {
  const { x: factoryLeft, y: factoryTop }: Point = factoryTopLeftPoint(zone, zoneGrid);
  const stopPoint: Point = tracksInsideFactory.stopPoints[trackPosition]!;
  return {
    factoryKey,
    at: { x: factoryLeft + stopPoint.x, y: factoryTop + stopPoint.y },
    wagonStops: tracksInsideFactory.wagonStops.map((wagonStop: WagonStop): WagonStop => ({ ...wagonStop, centreX: factoryLeft + wagonStop.centreX })),
  };
}

export function layYardPlatforms({ factoryKey, zone, tracksInsideFactory }: TrackedFactory, zoneGrid: ZoneGrid): YardPlatformLayout[] {
  const { x: factoryLeft, y: factoryTop }: Point = factoryTopLeftPoint(zone, zoneGrid);
  return tracksInsideFactory.yardPlatformRects.map((yardPlatformRect: Rect): YardPlatformLayout => ({
    factoryKey,
    rect: { ...yardPlatformRect, x: factoryLeft + yardPlatformRect.x, y: factoryTop + yardPlatformRect.y },
  }));
}

/** The corners without those that turn nothing: two at one place, or the middle one of three on one line. */
function turningCorners(cornerPoints: Point[]): Point[] {
  const keptCornerPoints: Point[] = [...cornerPoints];
  let uselessCornerIndex: number = keptCornerPoints.findIndex(turnsNothing);
  while (uselessCornerIndex >= 0) {
    keptCornerPoints.splice(uselessCornerIndex, 1);
    uselessCornerIndex = keptCornerPoints.findIndex(turnsNothing);
  }
  return keptCornerPoints;
}

function turnsNothing(cornerPoint: Point, cornerIndex: number, cornerPoints: Point[]): boolean {
  const previousCornerPoint: Point = cornerPoints.at(cornerIndex - 1)!;
  const nextCornerPoint: Point = cornerPoints[(cornerIndex + 1) % cornerPoints.length]!;
  const isSamePlace: boolean = previousCornerPoint.x === cornerPoint.x && previousCornerPoint.y === cornerPoint.y;
  const isOnUprightSide: boolean = previousCornerPoint.x === cornerPoint.x && cornerPoint.x === nextCornerPoint.x;
  const isOnLevelSide: boolean = previousCornerPoint.y === cornerPoint.y && cornerPoint.y === nextCornerPoint.y;
  return isSamePlace || isOnUprightSide || isOnLevelSide;
}
