// The closed tracks linking the factories, with the stops of their trains, the platforms built in the yards and the rails under the column platforms.
import type { ColumnFlow } from "../../api/generated/ColumnFlow";
import type { ColumnFactoryContentLayout, FactoryLayout, PlatformTrack, WagonStop } from "./factoryLayout";
import {
  FLOOR_MARGIN,
  PLATFORM_GAP,
  RAIL_WIDTH,
  SILO_SIZE,
  TRACK_CLEARANCE,
  TRACK_FROM_MIDDLE_OF_EAST_WALL,
  TRACK_PAST_MAIN,
} from "./floorMeasures";
import type { Point, Rect } from "./geometry";

/** Where the trains of a track stand in one of its two factories. */
export interface TrackStop {
  factory: FactoryLayout["kind"];
  /** On the centre line of the track, inside the factory: where the middle of a standing train is. */
  at: Point;
}

/** One closed track linking two factories: it enters each of them through gates in its wall and its trains stop once in each. */
export interface TrackLayout {
  /** The two factories it links, in the order of `FloorLayout.factories`. */
  between: [FactoryLayout["kind"], FactoryLayout["kind"]];
  /** The corners of its centre line, in the order a train runs them; every side is level or upright, and the last corner joins the first. */
  corners: Point[];
  /** One per factory of `between`, in the same order. */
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
  factory: FactoryLayout["kind"];
  rect: Rect;
}

/** Everything the trains need: the tracks, the platforms built for them, and the rails under the platforms of the columns. */
export interface TracksLayout {
  tracks: TrackLayout[];
  stationPlatforms: StationPlatformLayout[];
  rails: RailLayout[];
}

/** The part of a column factory its tracks are laid from. */
type TrackedColumnFactory = Pick<ColumnFactoryContentLayout, "factoryLayout" | "platformTrack">;

/** One track with the platforms built for it in the yards it runs through. */
interface TrackWithPlatforms {
  trackLayout: TrackLayout;
  stationPlatforms: StationPlatformLayout[];
}

/**
 * Lays one track per pair of factories, each running through both by gates in their walls. The tracks never cross. The main factory
 * has one yard line for its two tracks, and the column factories, one above the other, share theirs. A factory is null when the
 * floor does not have it.
 */
export function layTracks({ mainRect, factoryUp, factoryDown }: {
  mainRect: Rect | null;
  factoryUp: TrackedColumnFactory | null;
  factoryDown: TrackedColumnFactory | null;
}): TracksLayout {
  const tracksWithPlatforms: TrackWithPlatforms[] = [];
  if (mainRect && factoryUp) {
    tracksWithPlatforms.push(layTrackMainToUp(mainRect, factoryUp));
  }
  if (mainRect && factoryDown) {
    tracksWithPlatforms.push(layTrackMainToDown(mainRect, factoryDown));
  }
  if (factoryUp && factoryDown) {
    tracksWithPlatforms.push(layTrackUpToDown(factoryUp, factoryDown));
  }

  const rails: RailLayout[] = [];
  if (factoryUp) {
    rails.push(layRail(factoryUp, "top", mainRect));
  }
  if (factoryDown) {
    rails.push(layRail(factoryDown, "bottom", mainRect));
  }
  return {
    tracks: tracksWithPlatforms.map(({ trackLayout }) => trackLayout),
    stationPlatforms: tracksWithPlatforms.flatMap(({ stationPlatforms }) => stationPlatforms),
    rails,
  };
}

/** Out by the east wall of the main factory, across the upper factory along its platforms, back above both and in by the north wall. */
function layTrackMainToUp(mainRect: Rect, { factoryLayout, platformTrack }: TrackedColumnFactory): TrackWithPlatforms {
  const upRect = factoryLayout.rect;
  const yardX = yardTrackX(mainRect);
  const turnX = turnPastMainX(mainRect);
  const leavingY = mainRect.y + Math.floor(mainRect.h / 2) - TRACK_FROM_MIDDLE_OF_EAST_WALL;
  const platformsY = platformTrackCentreY(platformTrack);
  const eastX = trackPastEastWallX(upRect);
  const northY = Math.min(mainRect.y, upRect.y) - TRACK_CLEARANCE;
  const yard = layYardStop({ factoryKind: "main", trackX: yardX, fromY: mainRect.y, toY: leavingY });
  return {
    trackLayout: {
      between: ["main", "up"],
      corners: turningCorners([
        { x: yardX, y: leavingY },
        { x: turnX, y: leavingY },
        { x: turnX, y: platformsY },
        { x: eastX, y: platformsY },
        { x: eastX, y: northY },
        { x: yardX, y: northY },
      ]),
      stops: [yard.trackStop, columnPlatformsStop("up", platformTrack)],
    },
    stationPlatforms: [yard.stationPlatform],
  };
}

/** Out by the south wall of the main factory, under both, across the lower factory along its platforms, and in by the east wall. */
function layTrackMainToDown(mainRect: Rect, { factoryLayout, platformTrack }: TrackedColumnFactory): TrackWithPlatforms {
  const downRect = factoryLayout.rect;
  const mainBottom = mainRect.y + mainRect.h;
  const yardX = yardTrackX(mainRect);
  const turnX = turnPastMainX(mainRect);
  const enteringY = mainRect.y + Math.ceil(mainRect.h / 2) + TRACK_FROM_MIDDLE_OF_EAST_WALL;
  const platformsY = platformTrackCentreY(platformTrack);
  const eastX = trackPastEastWallX(downRect);
  const southY = Math.max(mainBottom, downRect.y + downRect.h) + TRACK_CLEARANCE;
  const yard = layYardStop({ factoryKind: "main", trackX: yardX, fromY: enteringY, toY: mainBottom });
  return {
    trackLayout: {
      between: ["main", "down"],
      corners: turningCorners([
        { x: yardX, y: enteringY },
        { x: yardX, y: southY },
        { x: eastX, y: southY },
        { x: eastX, y: platformsY },
        { x: turnX, y: platformsY },
        { x: turnX, y: enteringY },
      ]),
      stops: [yard.trackStop, columnPlatformsStop("down", platformTrack)],
    },
    stationPlatforms: [yard.stationPlatform],
  };
}

/** A rectangle on the east side of the two column factories, between their own platform tracks. */
function layTrackUpToDown(factoryUp: TrackedColumnFactory, factoryDown: TrackedColumnFactory): TrackWithPlatforms {
  const upRect = factoryUp.factoryLayout.rect;
  const downRect = factoryDown.factoryLayout.rect;
  const yardX = yardTrackX(upRect);
  const topY = platformTrackCentreY(factoryUp.platformTrack) + TRACK_CLEARANCE;
  const bottomY = platformTrackCentreY(factoryDown.platformTrack) - TRACK_CLEARANCE;
  const eastX = Math.max(trackPastEastWallX(upRect), trackPastEastWallX(downRect));
  const yardUp = layYardStop({ factoryKind: "up", trackX: yardX, fromY: topY, toY: upRect.y + upRect.h });
  const yardDown = layYardStop({ factoryKind: "down", trackX: yardX, fromY: downRect.y, toY: bottomY });
  return {
    trackLayout: {
      between: ["up", "down"],
      corners: turningCorners([
        { x: yardX, y: topY },
        { x: eastX, y: topY },
        { x: eastX, y: bottomY },
        { x: yardX, y: bottomY },
      ]),
      stops: [yardUp.trackStop, yardDown.trackStop],
    },
    stationPlatforms: [yardUp.stationPlatform, yardDown.stationPlatform],
  };
}

/** The centre line of the upright part of a track inside a factory, along its east wall. */
function yardTrackX(factoryRect: Rect): number {
  return factoryRect.x + factoryRect.w - FLOOR_MARGIN - RAIL_WIDTH / 2;
}

/** Where the tracks between the main factory and the column factories turn, on the open ground. */
function turnPastMainX(mainRect: Rect): number {
  return mainRect.x + mainRect.w + TRACK_PAST_MAIN;
}

/** The centre line of a track coming back around a column factory, or the end of the rail across it. */
function trackPastEastWallX(factoryRect: Rect): number {
  return factoryRect.x + factoryRect.w + TRACK_CLEARANCE;
}

function platformTrackCentreY({ topY }: PlatformTrack): number {
  return topY + RAIL_WIDTH / 2;
}

/** The stop in a yard, at the middle of the upright part of a track inside a factory, and the platform built west of it. */
function layYardStop({ factoryKind, trackX, fromY, toY }: {
  factoryKind: FactoryLayout["kind"];
  trackX: number;
  fromY: number;
  toY: number;
}): { trackStop: TrackStop; stationPlatform: StationPlatformLayout } {
  const stopY = (fromY + toY) / 2;
  const platformX = trackX - RAIL_WIDTH / 2 - PLATFORM_GAP - SILO_SIZE;
  return {
    trackStop: { factory: factoryKind, at: { x: trackX, y: stopY } },
    stationPlatform: { factory: factoryKind, rect: { x: platformX, y: stopY - SILO_SIZE / 2, w: SILO_SIZE, h: SILO_SIZE } },
  };
}

/** The stop along the platforms of a column factory, half-way between the first and the last. */
function columnPlatformsStop(factoryKind: ColumnFlow, platformTrack: PlatformTrack): TrackStop {
  const { wagonStops } = platformTrack;
  const middleX = (wagonStops[0]!.x + wagonStops.at(-1)!.x) / 2;
  return { factory: factoryKind, at: { x: middleX, y: platformTrackCentreY(platformTrack) } };
}

/** The rail under the platforms of a column factory, reaching out of it on both sides: to the turn of the track when there is a main factory. */
function layRail({ factoryLayout, platformTrack }: TrackedColumnFactory, side: RailLayout["side"], mainRect: Rect | null): RailLayout {
  const factoryRect = factoryLayout.rect;
  const leftX = mainRect ? turnPastMainX(mainRect) : factoryRect.x - TRACK_CLEARANCE;
  return {
    rect: { x: leftX, y: platformTrack.topY, w: trackPastEastWallX(factoryRect) - leftX, h: RAIL_WIDTH },
    side,
    lineKeys: platformTrack.lineKeys,
    stops: platformTrack.wagonStops,
  };
}

/** The corners without those that turn nothing: two at one place, or the middle one of three on one line. */
function turningCorners(corners: Point[]): Point[] {
  const keptCorners = [...corners];
  let uselessIndex = keptCorners.findIndex(turnsNothing);
  while (uselessIndex >= 0) {
    keptCorners.splice(uselessIndex, 1);
    uselessIndex = keptCorners.findIndex(turnsNothing);
  }
  return keptCorners;
}

function turnsNothing(corner: Point, cornerIndex: number, corners: Point[]): boolean {
  const previousCorner = corners.at(cornerIndex - 1)!;
  const nextCorner = corners[(cornerIndex + 1) % corners.length]!;
  const isSamePlace = previousCorner.x === corner.x && previousCorner.y === corner.y;
  const isOnUprightSide = previousCorner.x === corner.x && corner.x === nextCorner.x;
  const isOnLevelSide = previousCorner.y === corner.y && corner.y === nextCorner.y;
  return isSamePlace || isOnUprightSide || isOnLevelSide;
}
