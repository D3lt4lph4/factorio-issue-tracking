// A factory of columns: its lines side by side, consecutive ones of a group in a frame, the platforms and silos at their ends level along the tracks.
import type { Silo } from "../../../api/generated/Silo";
import type { Zone } from "../../../api/generated/Zone";
import { BeltState } from "../../../api/servedList/BeltState";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import { Shipping } from "../../../api/servedList/Shipping";
import type { ColumnFlow } from "../ColumnFlow";
import {
  COLUMN_GAP,
  COLUMN_NAME_AFTER_LEFT_EDGE,
  COLUMN_NAME_BELOW_ROOM_TOP,
  COLUMN_NAME_BELOW_STORAGE,
  COLUMN_NAME_ROOM_HEIGHT,
  FLOOR_MARGIN,
  GAP_INSIDE_GROUP_FRAME,
  GROUP_FRAME_GAP_INSIDE_NAME_ROOM,
  GROUP_FRAME_REACH_BEYOND_PLATFORMS,
  GROUP_GAP,
  GROUP_NAME_AFTER_FRAME_LEFT,
  GROUP_NAME_BELOW_ROOM_TOP,
  GROUP_NAME_ROOM_HEIGHT,
  HALF_TILE,
  RAIL_GAP,
  RAIL_WIDTH,
  SILO_SIZE,
  TRACK_PITCH,
} from "../floorMeasures";
import type { Point, Rect, Size } from "../geometry";
import { Flow } from "../line/Flow";
import { type ColumnReach, type LineLayout, columnReach, layLine, shortestSiloDistance } from "../line/lineLayout";
import type { LineWithFloor } from "../lineWithFloor";
import { layTrainStation, type TracksInsideFactory, type WagonStop } from "../track/tracksInsideFactory";
import type { FormedColumnFactory } from "./factoryFormation";
import { FactoryKind } from "./FactoryKind";

/** The columns of consecutive lines naming the same group, under its name. */
export interface GroupLayout {
  name: string;
  /** Around the group's columns. */
  rect: Rect;
  /** Where its name is written: at the top left of a group flowing down, at the bottom left of one flowing up. */
  nameAt: Point;
}

/** A line at its place among the columns of its factory, measured from the left of the factory. */
interface StandingColumn {
  lineWithFloor: LineWithFloor;
  /** The x of the middle of its belts. */
  centreX: number;
  /** The room it takes, its parked tanks and spilled items included. */
  leftX: number;
  rightX: number;
}

/** The columns of consecutive lines naming the same group, or none. */
interface StandingGroup {
  groupName: string | null;
  frameLeftX: number;
  frameRightX: number;
  standingColumns: StandingColumn[];
}

/** A factory of columns with its columns standing side by side, and the ground it needs. Its places are measured from its top left corner. */
export interface MeasuredColumnFactory {
  kind: typeof FactoryKind.Columns;
  factoryKey: string;
  zone: Zone;
  size: Size;
  tracksInsideFactory: TracksInsideFactory;
  formedColumnFactory: FormedColumnFactory;
  standingGroups: StandingGroup[];
  /** The distance from storage to platform or silo of its longest column: all its platforms and silos are level. */
  siloDistance: number;
  columnFactoryLevels: ColumnFactoryLevels;
}

/** `trackCount` tracks run along the ends of its columns, side by side; the first of them takes its room even on a floor without tracks. */
export function measureColumnFactory(formedColumnFactory: FormedColumnFactory, trackCount: number): MeasuredColumnFactory {
  const { factoryKey, zone, columnFlow, columnLinesWithFloor }: FormedColumnFactory = formedColumnFactory;
  const flow: Flow = lineFlowOf(columnFlow);
  const standingGroups: StandingGroup[] = standGroups(columnLinesWithFloor);
  const siloDistance: number = Math.max(...columnLinesWithFloor.map((columnLine: LineWithFloor): number => shortestSiloDistance(columnLine, flow)));
  const stationTracksHeight: number = RAIL_WIDTH + TRACK_PITCH * Math.max(0, trackCount - 1);
  const levelsOf: (siloDistance: number, stationTracksHeight: number) => ColumnFactoryLevels = columnFlow === FactoryFlow.Down ? levelsFlowingDown : levelsFlowingUp;
  const columnFactoryLevels: ColumnFactoryLevels = levelsOf(siloDistance, stationTracksHeight);
  const factoryWidth: number = standingGroups.at(-1)!.frameRightX + FLOOR_MARGIN;
  return {
    kind: FactoryKind.Columns,
    factoryKey,
    zone,
    size: {
      width: factoryWidth,
      height: 2 * FLOOR_MARGIN + stationTracksHeight + RAIL_GAP + SILO_SIZE + siloDistance + COLUMN_NAME_ROOM_HEIGHT + GROUP_NAME_ROOM_HEIGHT,
    },
    tracksInsideFactory: layTrainStation({ factoryWidth, topTrackCentreY: columnFactoryLevels.stationTracksTop + RAIL_WIDTH / 2, trackCount, wagonStops: wagonStopsOf(standingGroups) }),
    formedColumnFactory,
    standingGroups,
    siloDistance,
    columnFactoryLevels,
  };
}

/** One per column shipping by train, left to right, in the middle of its platform: a train passes the silos of the others by. */
function wagonStopsOf(standingGroups: StandingGroup[]): WagonStop[] {
  return standingGroups
    .flatMap(({ standingColumns }: StandingGroup): StandingColumn[] => standingColumns)
    .filter(({ lineWithFloor }: StandingColumn): boolean => lineWithFloor.line.ships_by === Shipping.Train)
    .map(({ lineWithFloor, centreX }: StandingColumn): WagonStop => ({ centreX, loadedWorkItemCount: loadedWorkItemCount(lineWithFloor.silo) }));
}

function lineFlowOf(columnFlow: ColumnFlow): Flow {
  return columnFlow === FactoryFlow.Down ? Flow.South : Flow.North;
}

/** The groups side by side in the order of the configuration; consecutive lines without a group stand together too, without a frame. */
function standGroups(columnLinesWithFloor: LineWithFloor[]): StandingGroup[] {
  const standingGroups: StandingGroup[] = [];
  let frameLeftX: number = FLOOR_MARGIN;
  for (const linesWithFloorOfGroup of consecutiveLinesByGroup(columnLinesWithFloor)) {
    const standingColumns: StandingColumn[] = standColumns(linesWithFloorOfGroup, frameLeftX + GAP_INSIDE_GROUP_FRAME);
    const frameRightX: number = standingColumns.at(-1)!.rightX + GAP_INSIDE_GROUP_FRAME;
    standingGroups.push({ groupName: linesWithFloorOfGroup[0]!.line.group, frameLeftX, frameRightX, standingColumns });
    frameLeftX = frameRightX + GROUP_GAP;
  }
  return standingGroups;
}

function consecutiveLinesByGroup(columnLinesWithFloor: LineWithFloor[]): LineWithFloor[][] {
  const linesWithFloorByGroup: LineWithFloor[][] = [];
  for (const columnLineWithFloor of columnLinesWithFloor) {
    const linesWithFloorOfCurrentGroup: LineWithFloor[] | undefined = linesWithFloorByGroup.at(-1);
    if (linesWithFloorOfCurrentGroup && linesWithFloorOfCurrentGroup[0]!.line.group === columnLineWithFloor.line.group) {
      linesWithFloorOfCurrentGroup.push(columnLineWithFloor);
    } else {
      linesWithFloorByGroup.push([columnLineWithFloor]);
    }
  }
  return linesWithFloorByGroup;
}

function standColumns(linesWithFloorOfGroup: LineWithFloor[], firstColumnLeftX: number): StandingColumn[] {
  const standingColumns: StandingColumn[] = [];
  let freeX: number = firstColumnLeftX;
  for (const lineWithFloor of linesWithFloorOfGroup) {
    const reach: ColumnReach = columnReach(lineWithFloor);
    // Rows and belts sit on whole tiles: the axis is on a half tile.
    const centreX: number = Math.ceil(freeX + reach.left) + HALF_TILE;
    const rightX: number = centreX + reach.right;
    standingColumns.push({ lineWithFloor, centreX, leftX: centreX - reach.left, rightX });
    freeX = rightX + COLUMN_GAP;
  }
  return standingColumns;
}

/** The heights at which the parts of a factory of columns stand, from its top. */
interface ColumnFactoryLevels {
  stationTracksTop: number;
  /** Where the first part of every column starts along its flow: its top when flowing down, its bottom when flowing up. */
  columnsStartY: number;
  lineNameY: number;
  groupNameY: number;
  frameTop: number;
  frameBottom: number;
}

/** From the top: the tracks, the platforms and silos, the columns down to their storages, level at the bottom, then their names and those of the groups. */
function levelsFlowingUp(siloDistance: number, stationTracksHeight: number): ColumnFactoryLevels {
  const stationTracksTop: number = FLOOR_MARGIN;
  const platformTop: number = stationTracksTop + stationTracksHeight + RAIL_GAP;
  const columnsStartY: number = platformTop + SILO_SIZE + siloDistance;
  const nameRoomBottom: number = columnsStartY + COLUMN_NAME_ROOM_HEIGHT + GROUP_NAME_ROOM_HEIGHT;
  return {
    stationTracksTop,
    columnsStartY,
    lineNameY: columnsStartY + COLUMN_NAME_BELOW_STORAGE,
    groupNameY: nameRoomBottom - GROUP_NAME_ROOM_HEIGHT,
    frameTop: platformTop - GROUP_FRAME_REACH_BEYOND_PLATFORMS,
    frameBottom: nameRoomBottom - GROUP_FRAME_GAP_INSIDE_NAME_ROOM,
  };
}

/** From the top: the names of the groups, those of the columns, the columns, the platforms and silos, then the tracks. */
function levelsFlowingDown(siloDistance: number): ColumnFactoryLevels {
  const nameRoomTop: number = FLOOR_MARGIN;
  const columnNameRoomTop: number = nameRoomTop + GROUP_NAME_ROOM_HEIGHT;
  const columnsStartY: number = columnNameRoomTop + COLUMN_NAME_ROOM_HEIGHT;
  const platformBottom: number = columnsStartY + siloDistance + SILO_SIZE;
  return {
    stationTracksTop: platformBottom + RAIL_GAP,
    columnsStartY,
    lineNameY: columnNameRoomTop + COLUMN_NAME_BELOW_ROOM_TOP,
    groupNameY: nameRoomTop + GROUP_NAME_BELOW_ROOM_TOP,
    frameTop: nameRoomTop + GROUP_FRAME_GAP_INSIDE_NAME_ROOM,
    frameBottom: platformBottom + GROUP_FRAME_REACH_BEYOND_PLATFORMS,
  };
}

/** A factory of columns laid out, with all it holds. */
export interface ColumnFactoryContentLayout {
  lineLayouts: LineLayout[];
  groupLayouts: GroupLayout[];
}

/** Lays the columns of a factory whose top left corner is given: their storages level at one end, their platforms and silos level at the other, along the tracks. */
export function layColumnFactory(measuredColumnFactory: MeasuredColumnFactory, factoryTopLeftPoint: Point): ColumnFactoryContentLayout {
  const { formedColumnFactory, standingGroups, siloDistance, columnFactoryLevels }: MeasuredColumnFactory = measuredColumnFactory;
  const flow: Flow = lineFlowOf(formedColumnFactory.columnFlow);
  const standingColumns: StandingColumn[] = standingGroups.flatMap((standingGroup: StandingGroup): StandingColumn[] => standingGroup.standingColumns);
  return {
    lineLayouts: standingColumns.map(({ lineWithFloor, centreX, leftX }: StandingColumn): LineLayout =>
      layLine({
        lineWithFloor,
        lineAxis: { flow, centreLine: factoryTopLeftPoint.x + centreX, startPosition: factoryTopLeftPoint.y + columnFactoryLevels.columnsStartY },
        namePoint: { x: factoryTopLeftPoint.x + leftX + COLUMN_NAME_AFTER_LEFT_EDGE, y: factoryTopLeftPoint.y + columnFactoryLevels.lineNameY },
        siloDistance,
        lastBeltState: BeltState.Moving,
      }),
    ),
    groupLayouts: layGroupFrames(standingGroups, columnFactoryLevels, factoryTopLeftPoint),
  };
}

function layGroupFrames(standingGroups: StandingGroup[], { frameTop, frameBottom, groupNameY }: ColumnFactoryLevels, factoryTopLeftPoint: Point): GroupLayout[] {
  const groupLayouts: GroupLayout[] = [];
  for (const { groupName, frameLeftX, frameRightX } of standingGroups) {
    if (groupName !== null) {
      groupLayouts.push({
        name: groupName,
        rect: { x: factoryTopLeftPoint.x + frameLeftX, y: factoryTopLeftPoint.y + frameTop, w: frameRightX - frameLeftX, h: frameBottom - frameTop },
        nameAt: { x: factoryTopLeftPoint.x + frameLeftX + GROUP_NAME_AFTER_FRAME_LEFT, y: factoryTopLeftPoint.y + groupNameY },
      });
    }
  }
  return groupLayouts;
}

/** Without a current iteration nothing is being loaded. */
function loadedWorkItemCount({ loading_rocket }: Silo): number {
  return loading_rocket ? loading_rocket.work_item_count : 0;
}
