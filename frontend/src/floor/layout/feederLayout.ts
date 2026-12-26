// The lines feeding a line, stacked on its left, and what joins them in front of it: merger, corners, side inlets and collecting belts.
import type { BeltState } from "../../api/servedList/BeltState";
import { BeltJunctionKind } from "./BeltJunctionKind";
import { BELT_WIDTH, HALF_TILE, LINE_NAME_AFTER_ROW_START, LINE_NAME_BELOW_ROW_TOP, MERGER_SIZE, ROW_ABOVE, ROW_BELOW } from "./floorMeasures";
import type { Point, Rect, Size } from "./geometry";
import { Flow } from "./line/Flow";
import { type BeltLayout, layLine, type LineLayout, rowLength, shortestSiloDistance } from "./line/lineLayout";
import type { LineNode } from "./lineTree";
import type { LineWithFloor } from "./lineWithFloor";
import { Side } from "./Side";

/** A side of a merger a belt comes in from; it leaves by the east. */
export type InletSide = Exclude<Side, typeof Side.East>;

/** Where the belts of the lines feeding a line join, right before its storage or first belt. */
export interface MergerLayout {
  intoLineKey: string;
  rect: Rect;
  /** The sides belts come in from, in the order north, west, south. */
  inlets: InletSide[];
  /** The state of the fed line's first belt, which the merger feeds. */
  state: BeltState;
}

/** Where a feeder's row turns onto the belt collecting into a merger: a corner for the outermost feeders, a side inlet (tee) for those in between. */
export interface BeltJunctionLayout {
  lineKey: string;
  kind: BeltJunctionKind;
  /** One tile. A corner tile is not part of any belt; a tee tile lies on the collecting belt. */
  rect: Rect;
  /** Where the collecting belt runs from this tile. */
  turn: Exclude<Flow, typeof Flow.East>;
  state: BeltState;
}

/** What brings the lines feeding a line together: the merger, the belts collecting into it from above and below, and where feeders turn onto them. */
export interface MergingLayout {
  mergerLayout: MergerLayout;
  collectingBeltLayouts: BeltLayout[];
  beltJunctionLayouts: BeltJunctionLayout[];
}

/** A line laid flowing east, with what joins its feeders in front of it; null when nothing feeds it. */
export interface FedLineLayout {
  lineLayout: LineLayout;
  mergingLayout: MergingLayout | null;
}

/** A line and the lines feeding it, with the size of the ground they take together. */
export interface MeasuredLineNode {
  lineWithFloor: LineWithFloor;
  measuredFeederLineNodes: MeasuredLineNode[];
  size: Size;
}

export function measureLineNode({ lineWithFloor, feederLineNodes }: LineNode): MeasuredLineNode {
  const measuredFeederLineNodes: MeasuredLineNode[] = feederLineNodes.map(measureLineNode);
  const ownLength: number = rowLength(lineWithFloor);
  if (measuredFeederLineNodes.length === 0) {
    return { lineWithFloor, measuredFeederLineNodes, size: { width: ownLength, height: ROW_HEIGHT } };
  }
  return {
    lineWithFloor,
    measuredFeederLineNodes,
    size: {
      width: widestOf(measuredFeederLineNodes) + MERGER_SIZE + ownLength,
      height: Math.max(ROW_HEIGHT, stackedHeight(measuredFeederLineNodes)),
    },
  };
}

const ROW_HEIGHT: number = ROW_ABOVE + ROW_BELOW;

export function widestOf(measuredLineNodes: MeasuredLineNode[]): number {
  return Math.max(...measuredLineNodes.map(({ size }: MeasuredLineNode): number => size.width));
}

export function stackedHeight(measuredLineNodes: MeasuredLineNode[]): number {
  return measuredLineNodes.reduce((height: number, { size }: MeasuredLineNode): number => height + size.height, 0);
}

/** A line flowing east and everything feeding it, laid; `beltY` is the centre line of the belts of the line itself. */
interface LaidLineNode {
  beltY: number;
  fedLineLayouts: FedLineLayout[];
}

/**
 * Lays a line flowing east and everything feeding it on the ground starting at `topLeftPoint`: the feeders stacked on its left, their
 * right ends level. The lines come in the order they are laid, each after its feeders; the line itself is the last.
 */
export function layLineNode({ measuredLineNode, topLeftPoint, lastBeltState }: {
  measuredLineNode: MeasuredLineNode;
  topLeftPoint: Point;
  lastBeltState: BeltState;
}): LaidLineNode {
  const { lineWithFloor, measuredFeederLineNodes }: MeasuredLineNode = measuredLineNode;
  if (measuredFeederLineNodes.length === 0) {
    const beltY: number = topLeftPoint.y + ROW_ABOVE;
    const lineLayout: LineLayout = layLineEastwards({ lineWithFloor, startX: topLeftPoint.x, beltY, lastBeltState });
    return { beltY, fedLineLayouts: [{ lineLayout, mergingLayout: null }] };
  }

  const firstBeltState: BeltState = lineWithFloor.stepsWithFloor[0]!.stationFloor.belt_state;
  const { feederBeltYs, fedLineLayoutsOfFeeders }: LaidFeeders = layFeeders(measuredLineNode, topLeftPoint, firstBeltState);
  const topFeederBeltY: number = feederBeltYs[0]!;
  const bottomFeederBeltY: number = feederBeltYs.at(-1)!;
  // Keep belts on whole tiles: rows sit on half tiles.
  const beltY: number = Math.floor((topFeederBeltY + bottomFeederBeltY) / 2) + HALF_TILE;
  const mergerX: number = topLeftPoint.x + widestOf(measuredFeederLineNodes);
  const mergingLayout: MergingLayout = layMerging({
    intoLineKey: lineWithFloor.line.key,
    mergerX,
    beltY,
    feederBeltYs,
    beltState: firstBeltState,
  });
  const lineLayout: LineLayout = layLineEastwards({ lineWithFloor, startX: mergerX + MERGER_SIZE, beltY, lastBeltState });
  return { beltY, fedLineLayouts: [...fedLineLayoutsOfFeeders, { lineLayout, mergingLayout }] };
}

function layLineEastwards({ lineWithFloor, startX, beltY, lastBeltState }: {
  lineWithFloor: LineWithFloor;
  startX: number;
  beltY: number;
  lastBeltState: BeltState;
}): LineLayout {
  return layLine({
    lineWithFloor,
    lineAxis: { flow: Flow.East, centreLine: beltY, startPosition: startX },
    namePoint: { x: startX + LINE_NAME_AFTER_ROW_START, y: beltY - ROW_ABOVE + LINE_NAME_BELOW_ROW_TOP },
    siloDistance: shortestSiloDistance(lineWithFloor, Flow.East),
    lastBeltState,
  });
}

/** The feeders of a line and everything feeding them, laid; `feederBeltYs` are the centre lines of their belts from top to bottom. */
interface LaidFeeders {
  feederBeltYs: number[];
  fedLineLayoutsOfFeeders: FedLineLayout[];
}

/** The feeders of a line stacked top to bottom, in the middle of the height the line and its feeders take together. */
function layFeeders(
  { measuredFeederLineNodes, size }: MeasuredLineNode,
  topLeftPoint: Point,
  fedLineFirstBeltState: BeltState,
): LaidFeeders {
  const feederBeltYs: number[] = [];
  const fedLineLayoutsOfFeeders: FedLineLayout[] = [];
  const feedersRightX: number = topLeftPoint.x + widestOf(measuredFeederLineNodes);
  let feederTop: number = topLeftPoint.y + (size.height - stackedHeight(measuredFeederLineNodes)) / 2;
  for (const measuredFeederLineNode of measuredFeederLineNodes) {
    const { beltY, fedLineLayouts }: LaidLineNode = layLineNode({
      measuredLineNode: measuredFeederLineNode,
      topLeftPoint: { x: feedersRightX - measuredFeederLineNode.size.width, y: feederTop },
      lastBeltState: fedLineFirstBeltState,
    });
    feederBeltYs.push(beltY);
    fedLineLayoutsOfFeeders.push(...fedLineLayouts);
    feederTop += measuredFeederLineNode.size.height;
  }
  return { feederBeltYs, fedLineLayoutsOfFeeders };
}

/** Where the lines feeding a line are brought together. The belts of its feeders all end at `mergerX`, `feederBeltYs` from top to bottom. */
interface MergingPlace {
  intoLineKey: string;
  mergerX: number;
  /** The centre line of the belts of the fed line. */
  beltY: number;
  feederBeltYs: number[];
  beltState: BeltState;
}

function layMerging(mergingPlace: MergingPlace): MergingLayout {
  return {
    mergerLayout: layMerger(mergingPlace),
    collectingBeltLayouts: layCollectingBelts(mergingPlace),
    beltJunctionLayouts: [...layCorners(mergingPlace), ...layTees(mergingPlace)],
  };
}

function layMerger({ intoLineKey, mergerX, beltY, feederBeltYs, beltState }: MergingPlace): MergerLayout {
  const inletSides: InletSide[] = [];
  if (feederBeltYs.some((feederBeltY: number): boolean => feederBeltY < beltY)) {
    inletSides.push(Side.North);
  }
  if (feederBeltYs.includes(beltY)) {
    inletSides.push(Side.West);
  }
  if (feederBeltYs.some((feederBeltY: number): boolean => feederBeltY > beltY)) {
    inletSides.push(Side.South);
  }
  return { intoLineKey, rect: { x: mergerX, y: beltY - MERGER_SIZE / 2, w: MERGER_SIZE, h: MERGER_SIZE }, inlets: inletSides, state: beltState };
}

/** From the corner of the topmost feeder down to the merger, and from the corner of the lowest one up to it. */
function layCollectingBelts({ intoLineKey, mergerX, beltY, feederBeltYs, beltState }: MergingPlace): BeltLayout[] {
  const cornerBottom: number = feederBeltYs[0]! + BELT_WIDTH / 2;
  const mergerTop: number = beltY - MERGER_SIZE / 2;
  const mergerBottom: number = beltY + MERGER_SIZE / 2;
  const cornerTop: number = feederBeltYs.at(-1)! - BELT_WIDTH / 2;
  const collectingBelt: Omit<BeltLayout, "rect" | "flow"> = { lineKey: intoLineKey, state: beltState, stepLabel: null, overflow: null };
  const collectingBeltLayouts: BeltLayout[] = [];
  if (mergerTop > cornerBottom) {
    const rect: Rect = { x: mergerX, y: cornerBottom, w: BELT_WIDTH, h: mergerTop - cornerBottom };
    collectingBeltLayouts.push({ ...collectingBelt, rect, flow: Flow.South });
  }
  if (cornerTop > mergerBottom) {
    const rect: Rect = { x: mergerX, y: mergerBottom, w: BELT_WIDTH, h: cornerTop - mergerBottom };
    collectingBeltLayouts.push({ ...collectingBelt, rect, flow: Flow.North });
  }
  return collectingBeltLayouts;
}

/** The topmost and the lowest feeder turn through a corner, unless they are level with the merger. */
function layCorners({ intoLineKey, mergerX, beltY, feederBeltYs, beltState }: MergingPlace): BeltJunctionLayout[] {
  return [feederBeltYs[0]!, feederBeltYs.at(-1)!]
    .filter((feederBeltY: number): boolean => feederBeltY !== beltY)
    .map((feederBeltY: number): BeltJunctionLayout => ({
      lineKey: intoLineKey,
      kind: BeltJunctionKind.Corner,
      rect: junctionTile(mergerX, feederBeltY),
      turn: feederBeltY < beltY ? Flow.South : Flow.North,
      state: beltState,
    }));
}

/** The feeders between the outermost ones join through a side inlet, unless they are level with the merger. */
function layTees({ intoLineKey, mergerX, beltY, feederBeltYs, beltState }: MergingPlace): BeltJunctionLayout[] {
  return feederBeltYs
    .slice(1, -1)
    .filter((feederBeltY: number): boolean => feederBeltY !== beltY)
    .map((feederBeltY: number): BeltJunctionLayout => ({
      lineKey: intoLineKey,
      kind: BeltJunctionKind.Tee,
      rect: junctionTile(mergerX, feederBeltY),
      turn: feederBeltY < beltY ? Flow.South : Flow.North,
      state: beltState,
    }));
}

function junctionTile(mergerX: number, feederBeltY: number): Rect {
  return { x: mergerX, y: feederBeltY - BELT_WIDTH / 2, w: BELT_WIDTH, h: BELT_WIDTH };
}
