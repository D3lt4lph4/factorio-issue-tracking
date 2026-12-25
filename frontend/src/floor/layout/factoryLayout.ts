// What the walled factories hold: the main one its lines and ore, the two others the columns of the lines shipping by train, standing in groups.
import type { ColumnFlow } from "../../api/generated/ColumnFlow";
import type { OrePatch } from "../../api/generated/OrePatch";
import type { Silo } from "../../api/generated/Silo";
import { type FedLineLayout, layLineNode, type MeasuredLineNode, measureLineNode, stackedHeight, widestOf } from "./feederLayout";
import {
  COLUMN_GAP,
  COLUMN_NAME_AFTER_LEFT_EDGE,
  COLUMN_NAME_BELOW_ROOM_TOP,
  COLUMN_NAME_BELOW_STORAGE,
  COLUMN_NAME_ROOM_HEIGHT,
  FLOOR_MARGIN,
  GAP_INSIDE_GROUP_FRAME,
  GROUP_FRAME_REACH_BEYOND_PLATFORMS,
  GROUP_FRAME_GAP_INSIDE_NAME_ROOM,
  GROUP_GAP,
  GROUP_NAME_AFTER_FRAME_LEFT,
  GROUP_NAME_BELOW_ROOM_TOP,
  GROUP_NAME_ROOM_HEIGHT,
  HALF_TILE,
  MAIN_MIN_HEIGHT,
  ORE_STRIP_WIDTH,
  RAIL_GAP,
  RAIL_WIDTH,
  SILO_SIZE,
  YARD_WIDTH,
} from "./floorMeasures";
import type { Point, Rect, Size } from "./geometry";
import type { Flow } from "./line/lineFlow";
import { columnReach, layLine, type LineLayout, shortestSiloDistance } from "./line/lineLayout";
import type { LineNode } from "./lineTree";
import type { LineWithFloor } from "./lineWithFloor";
import { layOrePatches, type OreLayout, orePatchesHeight } from "./oreLayout";

/**
 * One walled factory of the floor. The main one holds every line that does not ship by train, and the ore; the lines shipping by
 * train form two more, one for the columns flowing up and one for those flowing down. A factory without lines is not laid out.
 */
export interface FactoryLayout {
  kind: "main" | "up" | "down";
  /** "Main", or the group named by the first column of the factory. */
  name: string;
  /** The ground inside its wall. */
  rect: Rect;
  lineKeys: string[];
}

/** The columns of consecutive lines naming the same group, under its name. */
export interface GroupLayout {
  name: string;
  /** Around the group's columns. */
  rect: Rect;
  /** Where its name is written: at the top left of a group flowing down, at the bottom left of one flowing up. */
  nameAt: Point;
}

/** What the main factory holds, with the ground it needs. */
export interface MeasuredMainFactory {
  lineKeys: string[];
  /** The lines ending the flow, each with its feeders, in the order of the configuration. */
  measuredLineNodes: MeasuredLineNode[];
  orePatches: OrePatch[];
  size: Size;
}

/** Null when no line and no ore goes into a main factory. */
export function measureMainFactory({ lineKeys, lineNodes, orePatches, hasTracks }: {
  /** Of every line of the main factory, feeders included, in the order of the configuration. */
  lineKeys: string[];
  lineNodes: LineNode[];
  orePatches: OrePatch[];
  hasTracks: boolean;
}): MeasuredMainFactory | null {
  if (lineNodes.length === 0 && orePatches.length === 0) {
    return null;
  }
  const measuredLineNodes = lineNodes.map(measureLineNode);
  const linesWidth = Math.max(0, widestOf(measuredLineNodes));
  const contentHeight = Math.max(stackedHeight(measuredLineNodes), orePatchesHeight(orePatches));
  let width = 2 * FLOOR_MARGIN + oreStripWidth(orePatches) + linesWidth;
  let height = 2 * FLOOR_MARGIN + contentHeight;
  if (hasTracks) {
    // Room for the yard east of the lines; what the factory holds stays at its top.
    width += YARD_WIDTH;
    height = Math.max(height, MAIN_MIN_HEIGHT);
  }
  return { lineKeys, measuredLineNodes, orePatches, size: { width, height } };
}

/** The main factory laid out, with all it holds. */
export interface MainFactoryContentLayout {
  factoryLayout: FactoryLayout;
  fedLineLayouts: FedLineLayout[];
  oreLayouts: OreLayout[];
}

/** The lines ending the flow stand one under the other, each with its feeders on its left; the ore lies on a strip left of them all. */
export function layMainFactory({ lineKeys, measuredLineNodes, orePatches, size }: MeasuredMainFactory, factoryTop: number): MainFactoryContentLayout {
  const contentTop = factoryTop + FLOOR_MARGIN;
  const linesLeft = FLOOR_MARGIN + oreStripWidth(orePatches);
  const fedLineLayouts: FedLineLayout[] = [];
  let lineNodeTop = contentTop;
  for (const measuredLineNode of measuredLineNodes) {
    const topLeftPoint = { x: linesLeft, y: lineNodeTop };
    fedLineLayouts.push(...layLineNode({ measuredLineNode, topLeftPoint, lastBeltState: "moving" }).fedLineLayouts);
    lineNodeTop += measuredLineNode.size.height;
  }
  return {
    factoryLayout: { kind: "main", name: "Main", rect: { x: 0, y: factoryTop, w: size.width, h: size.height }, lineKeys },
    fedLineLayouts,
    oreLayouts: layOrePatches(orePatches, contentTop),
  };
}

function oreStripWidth(orePatches: OrePatch[]): number {
  return orePatches.length > 0 ? ORE_STRIP_WIDTH : 0;
}

/** A line shipping by train at its place among the columns of its factory. */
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

/** The lines shipping by train that flow the same way, standing side by side, with the ground their factory needs. */
export interface MeasuredColumnFactory {
  columnFlow: ColumnFlow;
  columnLinesWithFloor: LineWithFloor[];
  standingGroups: StandingGroup[];
  /** The width its groups take side by side. */
  groupsWidth: number;
  /** The distance from storage to platform of its longest column: all its platforms are level. */
  siloDistance: number;
  height: number;
}

/** Null when no line shipping by train flows this way. Its columns stand from `factoryLeft` on. */
export function measureColumnFactory({ columnFlow, columnLinesWithFloor, factoryLeft }: {
  columnFlow: ColumnFlow;
  columnLinesWithFloor: LineWithFloor[];
  factoryLeft: number;
}): MeasuredColumnFactory | null {
  if (columnLinesWithFloor.length === 0) {
    return null;
  }
  const groupsLeft = factoryLeft + FLOOR_MARGIN;
  const standingGroups = standGroups(columnLinesWithFloor, groupsLeft);
  const flow = lineFlowOf(columnFlow);
  const siloDistance = Math.max(...columnLinesWithFloor.map((columnLine) => shortestSiloDistance(columnLine, flow)));
  return {
    columnFlow,
    columnLinesWithFloor,
    standingGroups,
    groupsWidth: standingGroups.at(-1)!.frameRightX - groupsLeft,
    siloDistance,
    height: 2 * FLOOR_MARGIN + RAIL_WIDTH + RAIL_GAP + SILO_SIZE + siloDistance + COLUMN_NAME_ROOM_HEIGHT + GROUP_NAME_ROOM_HEIGHT,
  };
}

function lineFlowOf(columnFlow: ColumnFlow): Flow {
  return columnFlow === "down" ? "south" : "north";
}

/** The groups side by side in the order of the configuration; consecutive lines without a group stand together too, without a frame. */
function standGroups(columnLinesWithFloor: LineWithFloor[], groupsLeft: number): StandingGroup[] {
  const standingGroups: StandingGroup[] = [];
  let frameLeftX = groupsLeft;
  for (const linesWithFloorOfGroup of consecutiveLinesByGroup(columnLinesWithFloor)) {
    const standingColumns = standColumns(linesWithFloorOfGroup, frameLeftX + GAP_INSIDE_GROUP_FRAME);
    const frameRightX = standingColumns.at(-1)!.rightX;
    standingGroups.push({ groupName: linesWithFloorOfGroup[0]!.line.group, frameLeftX, frameRightX, standingColumns });
    frameLeftX = frameRightX + GROUP_GAP;
  }
  // Only the frame of the last group keeps a gap on its right; the others end at the room of their last column.
  standingGroups.at(-1)!.frameRightX += GAP_INSIDE_GROUP_FRAME;
  return standingGroups;
}

function consecutiveLinesByGroup(columnLinesWithFloor: LineWithFloor[]): LineWithFloor[][] {
  const linesWithFloorByGroup: LineWithFloor[][] = [];
  for (const columnLineWithFloor of columnLinesWithFloor) {
    const linesWithFloorOfCurrentGroup = linesWithFloorByGroup.at(-1);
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
  let freeX = firstColumnLeftX;
  for (const lineWithFloor of linesWithFloorOfGroup) {
    const reach = columnReach(lineWithFloor);
    // Rows and belts sit on whole tiles: the axis is on a half tile.
    const centreX = Math.ceil(freeX + reach.left) + HALF_TILE;
    const rightX = centreX + reach.right;
    standingColumns.push({ lineWithFloor, centreX, leftX: centreX - reach.left, rightX });
    freeX = rightX + COLUMN_GAP;
  }
  return standingColumns;
}

/** The heights at which the parts of a column factory stand; every one is a y. */
interface ColumnFactoryLevels {
  trackTop: number;
  /** Where the first part of every column starts along its flow: its top when flowing down, its bottom when flowing up. */
  columnsStartY: number;
  lineNameY: number;
  groupNameY: number;
  frameTop: number;
  frameBottom: number;
}

/** From the top: the track, the platforms, the columns down to their storages, level at the bottom, then their names and those of the groups. */
function levelsFlowingUp(factoryTop: number, siloDistance: number): ColumnFactoryLevels {
  const trackTop = factoryTop + FLOOR_MARGIN;
  const platformTop = trackTop + RAIL_WIDTH + RAIL_GAP;
  const columnsStartY = platformTop + SILO_SIZE + siloDistance;
  const nameRoomBottom = columnsStartY + COLUMN_NAME_ROOM_HEIGHT + GROUP_NAME_ROOM_HEIGHT;
  return {
    trackTop,
    columnsStartY,
    lineNameY: columnsStartY + COLUMN_NAME_BELOW_STORAGE,
    groupNameY: nameRoomBottom - GROUP_NAME_ROOM_HEIGHT,
    frameTop: platformTop - GROUP_FRAME_REACH_BEYOND_PLATFORMS,
    frameBottom: nameRoomBottom - GROUP_FRAME_GAP_INSIDE_NAME_ROOM,
  };
}

/** From the top: the names of the groups, those of the columns, the columns, the platforms, then the track. */
function levelsFlowingDown(factoryTop: number, siloDistance: number): ColumnFactoryLevels {
  const nameRoomTop = factoryTop + FLOOR_MARGIN;
  const columnNameRoomTop = nameRoomTop + GROUP_NAME_ROOM_HEIGHT;
  const columnsStartY = columnNameRoomTop + COLUMN_NAME_ROOM_HEIGHT;
  const platformBottom = columnsStartY + siloDistance + SILO_SIZE;
  return {
    trackTop: platformBottom + RAIL_GAP,
    columnsStartY,
    lineNameY: columnNameRoomTop + COLUMN_NAME_BELOW_ROOM_TOP,
    groupNameY: nameRoomTop + GROUP_NAME_BELOW_ROOM_TOP,
    frameTop: nameRoomTop + GROUP_FRAME_GAP_INSIDE_NAME_ROOM,
    frameBottom: platformBottom + GROUP_FRAME_REACH_BEYOND_PLATFORMS,
  };
}

/** Where a wagon stops for a line: the x of the middle of its platform, and how many work items its train carries so far. */
export interface WagonStop {
  x: number;
  loaded: number;
}

/** The part of a track under the platforms of a column factory, before it is known how far it runs on both sides. */
export interface PlatformTrack {
  topY: number;
  /** The lines whose platforms it serves, left to right. */
  lineKeys: string[];
  /** One per line, in the same order. */
  wagonStops: WagonStop[];
}

/** A column factory laid out, with all it holds. */
export interface ColumnFactoryContentLayout {
  factoryLayout: FactoryLayout;
  lineLayouts: LineLayout[];
  groupLayouts: GroupLayout[];
  platformTrack: PlatformTrack;
}

/** Lays the columns flowing one way on the ground `factoryRect`: their storages level at one end, their platforms level at the other, along the track. */
export function layColumnFactory(measuredColumnFactory: MeasuredColumnFactory, factoryRect: Rect): ColumnFactoryContentLayout {
  const { columnFlow, columnLinesWithFloor, standingGroups, siloDistance } = measuredColumnFactory;
  const levelsOf = columnFlow === "down" ? levelsFlowingDown : levelsFlowingUp;
  const columnFactoryLevels = levelsOf(factoryRect.y, siloDistance);
  const standingColumns = standingGroups.flatMap((standingGroup) => standingGroup.standingColumns);
  const lineKeys = columnLinesWithFloor.map(({ line }) => line.key);
  return {
    factoryLayout: { kind: columnFlow, name: columnLinesWithFloor[0]!.line.group ?? "By train", rect: factoryRect, lineKeys },
    lineLayouts: standingColumns.map(({ lineWithFloor, centreX, leftX }) =>
      layLine({
        lineWithFloor,
        lineAxis: { flow: lineFlowOf(columnFlow), centreLine: centreX, startPosition: columnFactoryLevels.columnsStartY },
        namePoint: { x: leftX + COLUMN_NAME_AFTER_LEFT_EDGE, y: columnFactoryLevels.lineNameY },
        siloDistance,
        lastBeltState: "moving",
      }),
    ),
    groupLayouts: layGroupFrames(standingGroups, columnFactoryLevels),
    platformTrack: {
      topY: columnFactoryLevels.trackTop,
      lineKeys,
      wagonStops: standingColumns.map(({ lineWithFloor, centreX }) => ({ x: centreX, loaded: loadedWorkItemCount(lineWithFloor.silo) })),
    },
  };
}

function layGroupFrames(standingGroups: StandingGroup[], { frameTop, frameBottom, groupNameY }: ColumnFactoryLevels): GroupLayout[] {
  const groupLayouts: GroupLayout[] = [];
  for (const { groupName, frameLeftX, frameRightX } of standingGroups) {
    if (groupName !== null) {
      groupLayouts.push({
        name: groupName,
        rect: { x: frameLeftX, y: frameTop, w: frameRightX - frameLeftX, h: frameBottom - frameTop },
        nameAt: { x: frameLeftX + GROUP_NAME_AFTER_FRAME_LEFT, y: groupNameY },
      });
    }
  }
  return groupLayouts;
}

/** Without a current iteration nothing is being loaded. */
function loadedWorkItemCount({ loading_rocket }: Silo): number {
  return loading_rocket ? loading_rocket.work_item_count : 0;
}
