// The lines feeding a line, stacked on its left, and what joins them in front of it: merger, corners, side inlets and collecting belts.
import type { BeltState } from "../../api/generated/BeltState";
import { BELT_WIDTH, LINE_NAME_AFTER_ROW_START, LINE_NAME_BELOW_ROW_TOP, MERGER_SIZE, ROW_ABOVE, ROW_BELOW } from "./floorMeasures";
import type { Point, Rect, Size } from "./geometry";
import { type BeltLayout, layLine, type LineLayout, rowLength, shortestSiloDistance } from "./line/lineLayout";
import type { LineNode } from "./lineTree";
import type { LineWithFloor } from "./lineWithFloor";

/** A side of a merger a belt comes in from; it leaves by the east. */
export type Side = "north" | "west" | "south";

/** Where the belts of the lines feeding a line join, right before its storage or first belt. */
export interface MergerLayout {
  intoLineKey: string;
  rect: Rect;
  /** The sides belts come in from, in the order north, west, south. */
  inlets: Side[];
  /** The state of the fed line's first belt, which the merger feeds. */
  state: BeltState;
}

/** Where a feeder's row turns onto the belt collecting into a merger: a corner for the outermost feeders, a side inlet (tee) for those in between. */
export interface BeltJunctionLayout {
  lineKey: string;
  kind: "corner" | "tee";
  /** One tile. A corner tile is not part of any belt; a tee tile lies on the collecting belt. */
  rect: Rect;
  /** Where the collecting belt runs from this tile. */
  turn: "south" | "north";
  state: BeltState;
}

/** What brings the lines feeding a line together: the merger, the belts collecting into it from above and below, and where feeders turn onto them. */
export interface MergingLayout {
  merger: MergerLayout;
  collectingBelts: BeltLayout[];
  junctions: BeltJunctionLayout[];
}

/** A line laid flowing east, with what joins its feeders in front of it; null when nothing feeds it. */
export interface FedLineLayout {
  lineLayout: LineLayout;
  merging: MergingLayout | null;
}

/** A line and the lines feeding it, with the size of the ground they take together. */
export interface MeasuredLineNode {
  lineWithFloor: LineWithFloor;
  measuredFeeders: MeasuredLineNode[];
  size: Size;
}

export function measureLineNode({ lineWithFloor, feeders }: LineNode): MeasuredLineNode {
  const measuredFeeders = feeders.map(measureLineNode);
  const ownLength = rowLength(lineWithFloor);
  if (measuredFeeders.length === 0) {
    return { lineWithFloor, measuredFeeders, size: { width: ownLength, height: ROW_HEIGHT } };
  }
  return {
    lineWithFloor,
    measuredFeeders,
    size: {
      width: widestOf(measuredFeeders) + MERGER_SIZE + ownLength,
      height: Math.max(ROW_HEIGHT, stackedHeight(measuredFeeders)),
    },
  };
}

const ROW_HEIGHT = ROW_ABOVE + ROW_BELOW;

export function widestOf(measuredLineNodes: MeasuredLineNode[]): number {
  return Math.max(...measuredLineNodes.map(({ size }) => size.width));
}

export function stackedHeight(measuredLineNodes: MeasuredLineNode[]): number {
  return measuredLineNodes.reduce((height, { size }) => height + size.height, 0);
}

/**
 * Lays a line flowing east and everything feeding it on the ground starting at `topLeft`: the feeders stacked on its left, their
 * right ends level. The lines come in the order they are laid, each after its feeders; the line itself is the last.
 */
export function layLineNode({ measuredLineNode, topLeft, lastBeltState }: {
  measuredLineNode: MeasuredLineNode;
  topLeft: Point;
  lastBeltState: BeltState;
}): { beltY: number; fedLineLayouts: FedLineLayout[] } {
  const { lineWithFloor, measuredFeeders } = measuredLineNode;
  if (measuredFeeders.length === 0) {
    const beltY = topLeft.y + ROW_ABOVE;
    const lineLayout = layLineEastwards({ lineWithFloor, startX: topLeft.x, beltY, lastBeltState });
    return { beltY, fedLineLayouts: [{ lineLayout, merging: null }] };
  }

  const firstBeltState = lineWithFloor.stepsWithFloor[0]!.stationFloor.belt_state;
  const { feederBeltYs, feederLayouts } = layFeeders(measuredLineNode, topLeft, firstBeltState);
  const topFeederBeltY = feederBeltYs[0]!;
  const bottomFeederBeltY = feederBeltYs.at(-1)!;
  // Keep belts on whole tiles: rows sit on half tiles.
  const beltY = Math.floor((topFeederBeltY + bottomFeederBeltY) / 2) + 0.5;
  const mergerX = topLeft.x + widestOf(measuredFeeders);
  const merging = layMerging({
    intoLineKey: lineWithFloor.line.key,
    mergerX,
    beltY,
    feederBeltYs,
    state: firstBeltState,
  });
  const lineLayout = layLineEastwards({ lineWithFloor, startX: mergerX + MERGER_SIZE, beltY, lastBeltState });
  return { beltY, fedLineLayouts: [...feederLayouts, { lineLayout, merging }] };
}

function layLineEastwards({ lineWithFloor, startX, beltY, lastBeltState }: {
  lineWithFloor: LineWithFloor;
  startX: number;
  beltY: number;
  lastBeltState: BeltState;
}): LineLayout {
  return layLine({
    lineWithFloor,
    lineAxis: { flow: "east", centreLine: beltY, startPosition: startX },
    nameAt: { x: startX + LINE_NAME_AFTER_ROW_START, y: beltY - ROW_ABOVE + LINE_NAME_BELOW_ROW_TOP },
    siloDistance: shortestSiloDistance(lineWithFloor, "east"),
    lastBeltState,
  });
}

/** The feeders of a line stacked top to bottom, in the middle of the height the line and its feeders take together. */
function layFeeders(
  { measuredFeeders, size }: MeasuredLineNode,
  topLeft: Point,
  fedLineFirstBeltState: BeltState,
): { feederBeltYs: number[]; feederLayouts: FedLineLayout[] } {
  const feederBeltYs: number[] = [];
  const feederLayouts: FedLineLayout[] = [];
  const feedersRightX = topLeft.x + widestOf(measuredFeeders);
  let feederTop = topLeft.y + (size.height - stackedHeight(measuredFeeders)) / 2;
  for (const measuredFeeder of measuredFeeders) {
    const { beltY, fedLineLayouts } = layLineNode({
      measuredLineNode: measuredFeeder,
      topLeft: { x: feedersRightX - measuredFeeder.size.width, y: feederTop },
      lastBeltState: fedLineFirstBeltState,
    });
    feederBeltYs.push(beltY);
    feederLayouts.push(...fedLineLayouts);
    feederTop += measuredFeeder.size.height;
  }
  return { feederBeltYs, feederLayouts };
}

/** Where the lines feeding a line are brought together. The belts of its feeders all end at `mergerX`, `feederBeltYs` from top to bottom. */
interface MergingPlace {
  intoLineKey: string;
  mergerX: number;
  /** The centre line of the belts of the fed line. */
  beltY: number;
  feederBeltYs: number[];
  state: BeltState;
}

function layMerging(mergingPlace: MergingPlace): MergingLayout {
  return {
    merger: layMerger(mergingPlace),
    collectingBelts: layCollectingBelts(mergingPlace),
    junctions: [...layCorners(mergingPlace), ...layTees(mergingPlace)],
  };
}

function layMerger({ intoLineKey, mergerX, beltY, feederBeltYs, state }: MergingPlace): MergerLayout {
  const inlets: Side[] = [];
  if (feederBeltYs.some((feederBeltY) => feederBeltY < beltY)) {
    inlets.push("north");
  }
  if (feederBeltYs.includes(beltY)) {
    inlets.push("west");
  }
  if (feederBeltYs.some((feederBeltY) => feederBeltY > beltY)) {
    inlets.push("south");
  }
  return { intoLineKey, rect: { x: mergerX, y: beltY - MERGER_SIZE / 2, w: MERGER_SIZE, h: MERGER_SIZE }, inlets, state };
}

/** From the corner of the topmost feeder down to the merger, and from the corner of the lowest one up to it. */
function layCollectingBelts({ intoLineKey, mergerX, beltY, feederBeltYs, state }: MergingPlace): BeltLayout[] {
  const cornerBottom = feederBeltYs[0]! + BELT_WIDTH / 2;
  const mergerTop = beltY - MERGER_SIZE / 2;
  const mergerBottom = beltY + MERGER_SIZE / 2;
  const cornerTop = feederBeltYs.at(-1)! - BELT_WIDTH / 2;
  const collectingBelt = { lineKey: intoLineKey, state, stepLabel: null, overflow: null };
  const collectingBelts: BeltLayout[] = [];
  if (mergerTop > cornerBottom) {
    const rect = { x: mergerX, y: cornerBottom, w: BELT_WIDTH, h: mergerTop - cornerBottom };
    collectingBelts.push({ ...collectingBelt, rect, flow: "south" });
  }
  if (cornerTop > mergerBottom) {
    const rect = { x: mergerX, y: mergerBottom, w: BELT_WIDTH, h: cornerTop - mergerBottom };
    collectingBelts.push({ ...collectingBelt, rect, flow: "north" });
  }
  return collectingBelts;
}

/** The topmost and the lowest feeder turn through a corner, unless they are level with the merger. */
function layCorners({ intoLineKey, mergerX, beltY, feederBeltYs, state }: MergingPlace): BeltJunctionLayout[] {
  return [feederBeltYs[0]!, feederBeltYs.at(-1)!]
    .filter((feederBeltY) => feederBeltY !== beltY)
    .map((feederBeltY) => ({
      lineKey: intoLineKey,
      kind: "corner",
      rect: junctionTile(mergerX, feederBeltY),
      turn: feederBeltY < beltY ? "south" : "north",
      state,
    }));
}

/** The feeders between the outermost ones join through a side inlet, unless they are level with the merger. */
function layTees({ intoLineKey, mergerX, beltY, feederBeltYs, state }: MergingPlace): BeltJunctionLayout[] {
  return feederBeltYs
    .slice(1, -1)
    .filter((feederBeltY) => feederBeltY !== beltY)
    .map((feederBeltY) => ({
      lineKey: intoLineKey,
      kind: "tee",
      rect: junctionTile(mergerX, feederBeltY),
      turn: feederBeltY < beltY ? "south" : "north",
      state,
    }));
}

function junctionTile(mergerX: number, feederBeltY: number): Rect {
  return { x: mergerX, y: feederBeltY - BELT_WIDTH / 2, w: BELT_WIDTH, h: BELT_WIDTH };
}
