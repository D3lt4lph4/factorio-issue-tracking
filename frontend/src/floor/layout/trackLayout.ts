// The closed tracks linking the factories, with the stops of their trains, the platforms built in the yards and the rails under the column platforms.
import type { ColumnFactoryContentLayout, FactoryLayout, PlatformTrack, WagonStop } from "./factoryLayout";
import {
  FLOOR_MARGIN,
  PLATFORM_GAP,
  RAIL_WIDTH,
  SILO_SIZE,
  TRACK_CLEARANCE,
  TRACK_FROM_MIDDLE_OF_EAST_WALL,
  TRACK_DISTANCE_PAST_MAIN,
} from "./floorMeasures";
import type { Point, Rect } from "./geometry";

/** Where the trains of a track stand in one of its two factories. */
export interface TrackStop {
  factoryKey: string;
  /** On the centre line of the track, inside the factory: where the middle of a standing train is. */
  at: Point;
}

/** One closed track linking two factories: it enters each of them through gates in its wall and its trains stop once in each. */
export interface TrackLayout {
  /** The keys of the two factories it links, in the order of `FloorLayout.factories`. */
  linkedFactoryKeys: [string, string];
  /** The corners of its centre line, in the order a train runs them; every side is level or upright, and the last corner joins the first. */
  corners: Point[];
  /** One per factory of `linkedFactoryKeys`, in the same order. */
  stops: [TrackStop, TrackStop];
}

/** The track under the platforms of the lines that ship by train: the level side of a factory's track across that factory. */
export interface RailLayout {
  rect: Rect;
  /** Above the platforms of the columns that flow up, or under those of the columns that flow down. */
  side: "top" | "bottom";
  /** The lines whose platforms the track serves, left to right. */
  lineKeys: string[];
  /** Where a wagon stops for each line, in the same order. */
  stops: WagonStop[];
}

/** A platform built beside a track inside a factory, where its trains stop away from the platforms of the columns. */
export interface StationPlatformLayout {
  factoryKey: string;
  rect: Rect;
}

/** Everything the trains need: the tracks, the platforms built for them, and the rails under the platforms of the columns. */
export interface TracksLayout {
  trackLayouts: TrackLayout[];
  stationPlatformLayouts: StationPlatformLayout[];
  railLayouts: RailLayout[];
}

/** The part of a column factory its tracks are laid from. */
type TrackedColumnFactory = Pick<ColumnFactoryContentLayout, "factoryLayout" | "columnFlow" | "platformTrack">;

/** One track with the platforms built for it in the yards it runs through. */
interface TrackWithPlatforms {
  trackLayout: TrackLayout;
  stationPlatformLayouts: StationPlatformLayout[];
}

/**
 * Lays one track per pair of factories, each running through both by gates in their walls. The tracks never cross. The main factory
 * has one yard line for its two tracks, and the column factories, one above the other, share theirs. Knows three shapes: from the main
 * factory (null when the floor has none) to columns flowing up, from it to columns flowing down, and from columns flowing up to columns
 * flowing down under them.
 */
export function layTracks(mainFactoryLayout: FactoryLayout | null, trackedColumnFactories: TrackedColumnFactory[]): TracksLayout {
  const tracksWithPlatforms: TrackWithPlatforms[] = [];
  if (mainFactoryLayout) {
    for (const trackedColumnFactory of trackedColumnFactories) {
      const layTrackFromMain = trackedColumnFactory.columnFlow === "up" ? layTrackFromMainToColumnsFlowingUp : layTrackFromMainToColumnsFlowingDown;
      tracksWithPlatforms.push(layTrackFromMain(mainFactoryLayout, trackedColumnFactory));
    }
  }
  const trackedColumnFactoryFlowingUp = trackedColumnFactories.find(({ columnFlow }) => columnFlow === "up");
  const trackedColumnFactoryFlowingDown = trackedColumnFactories.find(({ columnFlow }) => columnFlow === "down");
  if (trackedColumnFactoryFlowingUp && trackedColumnFactoryFlowingDown) {
    tracksWithPlatforms.push(layTrackBetweenColumnFactories(trackedColumnFactoryFlowingUp, trackedColumnFactoryFlowingDown));
  }
  return {
    trackLayouts: tracksWithPlatforms.map(({ trackLayout }) => trackLayout),
    stationPlatformLayouts: tracksWithPlatforms.flatMap(({ stationPlatformLayouts }) => stationPlatformLayouts),
    railLayouts: trackedColumnFactories.map((trackedColumnFactory) => layRail(trackedColumnFactory, mainFactoryLayout)),
  };
}

/** Out by the east wall of the main factory, across the column factory along its platforms, back above both and in by the north wall. */
function layTrackFromMainToColumnsFlowingUp(mainFactoryLayout: FactoryLayout, trackedColumnFactory: TrackedColumnFactory): TrackWithPlatforms {
  const mainRect = mainFactoryLayout.rect;
  const columnFactoryRect = trackedColumnFactory.factoryLayout.rect;
  const yardX = yardTrackX(mainRect);
  const turnX = turnPastMainX(mainRect);
  const leavingY = mainRect.y + Math.floor(mainRect.h / 2) - TRACK_FROM_MIDDLE_OF_EAST_WALL;
  const platformsY = platformTrackCentreY(trackedColumnFactory.platformTrack);
  const eastX = trackPastEastWallX(columnFactoryRect);
  const northY = Math.min(mainRect.y, columnFactoryRect.y) - TRACK_CLEARANCE;
  const yard = layYardStop({ factoryKey: mainFactoryLayout.factoryKey, trackX: yardX, fromY: mainRect.y, toY: leavingY });
  return {
    trackLayout: {
      linkedFactoryKeys: [mainFactoryLayout.factoryKey, trackedColumnFactory.factoryLayout.factoryKey],
      corners: turningCorners([
        { x: yardX, y: leavingY },
        { x: turnX, y: leavingY },
        { x: turnX, y: platformsY },
        { x: eastX, y: platformsY },
        { x: eastX, y: northY },
        { x: yardX, y: northY },
      ]),
      stops: [yard.trackStop, columnPlatformsStop(trackedColumnFactory)],
    },
    stationPlatformLayouts: [yard.stationPlatformLayout],
  };
}

/** Out by the south wall of the main factory, under both, across the column factory along its platforms, and in by the east wall. */
function layTrackFromMainToColumnsFlowingDown(mainFactoryLayout: FactoryLayout, trackedColumnFactory: TrackedColumnFactory): TrackWithPlatforms {
  const mainRect = mainFactoryLayout.rect;
  const columnFactoryRect = trackedColumnFactory.factoryLayout.rect;
  const mainBottom = mainRect.y + mainRect.h;
  const yardX = yardTrackX(mainRect);
  const turnX = turnPastMainX(mainRect);
  const enteringY = mainRect.y + Math.ceil(mainRect.h / 2) + TRACK_FROM_MIDDLE_OF_EAST_WALL;
  const platformsY = platformTrackCentreY(trackedColumnFactory.platformTrack);
  const eastX = trackPastEastWallX(columnFactoryRect);
  const southY = Math.max(mainBottom, columnFactoryRect.y + columnFactoryRect.h) + TRACK_CLEARANCE;
  const yard = layYardStop({ factoryKey: mainFactoryLayout.factoryKey, trackX: yardX, fromY: enteringY, toY: mainBottom });
  return {
    trackLayout: {
      linkedFactoryKeys: [mainFactoryLayout.factoryKey, trackedColumnFactory.factoryLayout.factoryKey],
      corners: turningCorners([
        { x: yardX, y: enteringY },
        { x: yardX, y: southY },
        { x: eastX, y: southY },
        { x: eastX, y: platformsY },
        { x: turnX, y: platformsY },
        { x: turnX, y: enteringY },
      ]),
      stops: [yard.trackStop, columnPlatformsStop(trackedColumnFactory)],
    },
    stationPlatformLayouts: [yard.stationPlatformLayout],
  };
}

/** A rectangle on the east side of two column factories, between their own platform tracks: the upper one flows up and the lower one down. */
function layTrackBetweenColumnFactories(upperTrackedColumnFactory: TrackedColumnFactory, lowerTrackedColumnFactory: TrackedColumnFactory): TrackWithPlatforms {
  const { factoryKey: upperFactoryKey, rect: upperRect } = upperTrackedColumnFactory.factoryLayout;
  const { factoryKey: lowerFactoryKey, rect: lowerRect } = lowerTrackedColumnFactory.factoryLayout;
  const yardX = yardTrackX(upperRect);
  const topY = platformTrackCentreY(upperTrackedColumnFactory.platformTrack) + TRACK_CLEARANCE;
  const bottomY = platformTrackCentreY(lowerTrackedColumnFactory.platformTrack) - TRACK_CLEARANCE;
  const eastX = Math.max(trackPastEastWallX(upperRect), trackPastEastWallX(lowerRect));
  const upperYard = layYardStop({ factoryKey: upperFactoryKey, trackX: yardX, fromY: topY, toY: upperRect.y + upperRect.h });
  const lowerYard = layYardStop({ factoryKey: lowerFactoryKey, trackX: yardX, fromY: lowerRect.y, toY: bottomY });
  return {
    trackLayout: {
      linkedFactoryKeys: [upperFactoryKey, lowerFactoryKey],
      corners: turningCorners([
        { x: yardX, y: topY },
        { x: eastX, y: topY },
        { x: eastX, y: bottomY },
        { x: yardX, y: bottomY },
      ]),
      stops: [upperYard.trackStop, lowerYard.trackStop],
    },
    stationPlatformLayouts: [upperYard.stationPlatformLayout, lowerYard.stationPlatformLayout],
  };
}

/** The centre line of the upright part of a track inside a factory, along its east wall. */
function yardTrackX(factoryRect: Rect): number {
  return factoryRect.x + factoryRect.w - FLOOR_MARGIN - RAIL_WIDTH / 2;
}

/** Where the tracks between the main factory and the column factories turn, on the open ground. */
function turnPastMainX(mainRect: Rect): number {
  return mainRect.x + mainRect.w + TRACK_DISTANCE_PAST_MAIN;
}

/** The centre line of a track coming back around a column factory, or the end of the rail across it. */
function trackPastEastWallX(factoryRect: Rect): number {
  return factoryRect.x + factoryRect.w + TRACK_CLEARANCE;
}

function platformTrackCentreY({ topY }: PlatformTrack): number {
  return topY + RAIL_WIDTH / 2;
}

/** The stop in a yard, at the middle of the upright part of a track inside a factory, and the platform built west of it. */
function layYardStop({ factoryKey, trackX, fromY, toY }: {
  factoryKey: string;
  trackX: number;
  fromY: number;
  toY: number;
}): { trackStop: TrackStop; stationPlatformLayout: StationPlatformLayout } {
  const stopY = (fromY + toY) / 2;
  const platformX = trackX - RAIL_WIDTH / 2 - PLATFORM_GAP - SILO_SIZE;
  return {
    trackStop: { factoryKey, at: { x: trackX, y: stopY } },
    stationPlatformLayout: { factoryKey, rect: { x: platformX, y: stopY - SILO_SIZE / 2, w: SILO_SIZE, h: SILO_SIZE } },
  };
}

/** The stop along the platforms of a column factory, half-way between the first and the last. */
function columnPlatformsStop({ factoryLayout, platformTrack }: TrackedColumnFactory): TrackStop {
  const { wagonStops } = platformTrack;
  const middleX = (wagonStops[0]!.x + wagonStops.at(-1)!.x) / 2;
  return { factoryKey: factoryLayout.factoryKey, at: { x: middleX, y: platformTrackCentreY(platformTrack) } };
}

/** The rail under the platforms of a column factory, reaching out of it on both sides: to the turn of the track when there is a main factory. */
function layRail({ factoryLayout, columnFlow, platformTrack }: TrackedColumnFactory, mainFactoryLayout: FactoryLayout | null): RailLayout {
  const factoryRect = factoryLayout.rect;
  const leftX = mainFactoryLayout ? turnPastMainX(mainFactoryLayout.rect) : factoryRect.x - TRACK_CLEARANCE;
  return {
    rect: { x: leftX, y: platformTrack.topY, w: trackPastEastWallX(factoryRect) - leftX, h: RAIL_WIDTH },
    side: columnFlow === "up" ? "top" : "bottom",
    lineKeys: platformTrack.lineKeys,
    stops: platformTrack.wagonStops,
  };
}

/** The corners without those that turn nothing: two at one place, or the middle one of three on one line. */
function turningCorners(cornerPoints: Point[]): Point[] {
  const keptCornerPoints = [...cornerPoints];
  let uselessIndex = keptCornerPoints.findIndex(turnsNothing);
  while (uselessIndex >= 0) {
    keptCornerPoints.splice(uselessIndex, 1);
    uselessIndex = keptCornerPoints.findIndex(turnsNothing);
  }
  return keptCornerPoints;
}

function turnsNothing(cornerPoint: Point, cornerIndex: number, cornerPoints: Point[]): boolean {
  const previousCornerPoint = cornerPoints.at(cornerIndex - 1)!;
  const nextCornerPoint = cornerPoints[(cornerIndex + 1) % cornerPoints.length]!;
  const isSamePlace = previousCornerPoint.x === cornerPoint.x && previousCornerPoint.y === cornerPoint.y;
  const isOnUprightSide = previousCornerPoint.x === cornerPoint.x && cornerPoint.x === nextCornerPoint.x;
  const isOnLevelSide = previousCornerPoint.y === cornerPoint.y && cornerPoint.y === nextCornerPoint.y;
  return isSamePlace || isOnUprightSide || isOnLevelSide;
}
