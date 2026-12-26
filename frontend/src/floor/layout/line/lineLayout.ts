// One line laid along its flow, east, south or north: its name, storage tank, parked tanks, spilled items, belts, stations with their work
// items, exit chests, and the silo or platform at its end.
import type { FloorWorkItem } from "../../../api/generated/FloorWorkItem";
import type { Line } from "../../../api/generated/Line";
import type { Silo } from "../../../api/generated/Silo";
import type { StationFloor } from "../../../api/generated/StationFloor";
import type { Step } from "../../../api/generated/Step";
import type { StorageFloor } from "../../../api/generated/StorageFloor";
import type { StrayWorkItem } from "../../../api/generated/StrayWorkItem";
import type { BeltState } from "../../../api/servedList/BeltState";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import { LineDestinationKind } from "../../../api/servedList/LineDestinationKind";
import { Shipping } from "../../../api/servedList/Shipping";
import { WorkItemPlace } from "../../../api/servedList/WorkItemPlace";
import type { ColumnFlow } from "../ColumnFlow";
import {
  BELT_MIN_LENGTH,
  BELT_WIDTH,
  EXIT_CHEST_SIZE,
  EXIT_NAME_ROOM_HEIGHT,
  EXIT_NAME_WIDTH,
  EXIT_SLOT_LENGTH,
  EXIT_SLOT_LENGTH_ON_COLUMN,
  GAP_AFTER_LAST_STATION,
  GAP_BESIDE_BELT,
  MACHINE_HEIGHT,
  OUT_BELT_MIN_LENGTH,
  PARKED_GAP,
  PARKED_HEIGHT,
  PARKED_PIPE_LENGTH,
  PARKED_PIPE_LENGTH_ON_ROW,
  PARKED_WIDTH,
  PLATFORM_NAME_ROOM_HEIGHT,
  SILO_SIZE,
  SMALL_SILO_SIZE,
  SPILL_HEIGHT,
  SPILL_WIDTH,
  STATION_NAME_ROOM_HEIGHT,
  STATION_WARNING_ROOM_WIDTH,
  TANK_HEIGHT,
  TANK_WIDTH,
} from "../floorMeasures";
import type { Point, Rect, Size } from "../geometry";
import { type BeltPile, type BeltSpot, beltLength, beltPile } from "./beltPile";
import { Flow } from "./Flow";
import { lengthAlongFlow, type LineAxis, type PlaceOnAxis, placeOnCentreLine, pointOnAxis, rectOnAxis } from "./lineFlow";
import { LinePart } from "./LinePart";
import { PipeSide } from "./PipeSide";
import { machineWidth, stationPlaces } from "./stationPlaces";
import type { LineWithFloor, ParkedTankWithWorkItems, StepWithFloor, ExitWithCount } from "../lineWithFloor";

export interface LineNameLayout {
  lineKey: string;
  text: string;
  at: Point;
}

/** A line's storage: a tank before its first belt, after the merger where feeders join. */
export interface StorageLayout {
  lineKey: string;
  lineName: string;
  storageFloor: StorageFloor;
  rect: Rect;
  /** The line takes only work items created by e-mail: the storage is drawn as a mailbox. */
  byEmail: boolean;
  /** The storage's name is written under it, not above: on a column that flows up, its first belt is above it. */
  nameBelow: boolean;
}

/** A parked tank of a line: the open work items set aside, beside its storage. Only a tank that holds some is laid out. */
export interface ParkedTankLayout {
  lineKey: string;
  lineName: string;
  /** The name the configuration gives the tank, for example `Out of scope`. */
  name: string;
  /** The label of the tank: with the line, it tells the tank apart. */
  label: string;
  /** The position of the tank among those of its line. */
  tone: number;
  rect: Rect;
  /** The side of the tank its pipe leaves from, towards the storage of the line or, without one, its first belt. */
  pipe: PipeSide;
  workItems: StrayWorkItem[];
}

/** The work items that fell off a line, on the ground beside its first belt; only when there are some. */
export interface SpillLayout {
  lineKey: string;
  lineName: string;
  rect: Rect;
  workItems: StrayWorkItem[];
}

/** A belt of a line: before a station, after the last one, or collecting the lines that feed it. */
export interface BeltLayout {
  lineKey: string;
  rect: Rect;
  flow: Flow;
  state: BeltState;
  /** The station this belt leads into; null for belts joining lines or leading out of a line. */
  stepLabel: string | null;
  overflow: { at: Point; count: number } | null;
}

/** A step of a line as its machine on the floor. */
export interface StationLayout {
  lineKey: string;
  lineName: string;
  /** Position of the line in the configuration. */
  lineIndex: number;
  step: Step;
  stationFloor: StationFloor;
  /** The machine body. */
  rect: Rect;
  /** Centres of its places, as many as the step has. */
  slots: Point[];
}

/** A work item on a line: in one of the places of its station, or waiting on the belt before it. */
export interface WorkItemLayout {
  workItem: FloorWorkItem;
  lineKey: string;
  stepLabel: string;
  centre: Point;
  on: LinePart;
}

/** A small chest beside a line's last station, counting the items that left the line by one of its exits. */
export interface ChestLayout {
  lineKey: string;
  rect: Rect;
  /** The exit's name. */
  label: string;
  exitLabel: string;
  count: number;
}

/**
 * What stands at the end of a line: a large rocket silo or a train platform for a line that ends, a small silo beside the last
 * station for a line that feeds another.
 */
export interface SiloLayout {
  lineKey: string;
  rect: Rect;
  /** True for the silo of a line that feeds another. */
  small: boolean;
  /** What carries the items away: the rocket of a silo, or the train stopping at a platform. */
  vehicle: Shipping;
  /** At the end of a column that flows up: the tracks of the factory run above it, not under it. */
  trackAbove: boolean;
  /** The `ends_at` state of a line that ends; "closed" for a line that feeds another. */
  label: string;
  /** Everything the line ever released (closed, for a line that feeds another); what the silo shows when it has no rocket. */
  releasedWorkItemCount: number;
  /** The line's rockets: the one being loaded, its items and the launched ones. */
  silo: Silo;
}

/** The centre line of a line flowing east, from the start of its first part to the end of its last belt, and the line it feeds. */
export interface RowLayout {
  lineKey: string;
  y: number;
  startX: number;
  endX: number;
  feeds: string | null;
  /** The line takes only work items created by e-mail. */
  byEmail: boolean;
}

/** The vertical axis of a column, storage and platform or silo included. */
export interface ColumnLayout {
  lineKey: string;
  x: number;
  top: number;
  bottom: number;
  /** The sides of the room it takes, its parked tanks, its spilled items and the names of its exits included. */
  left: number;
  right: number;
  /** The line takes only work items created by e-mail. */
  byEmail: boolean;
  /** Down: the storage on top and the platform or silo at the bottom. Up: the other way round. */
  flow: ColumnFlow;
}

/** One line and all its parts, laid on the floor. */
export interface LineLayout {
  lineNameLayout: LineNameLayout;
  storageLayout: StorageLayout | null;
  parkedTankLayouts: ParkedTankLayout[];
  spillLayout: SpillLayout | null;
  /** One before each station, then the last belt. */
  beltLayouts: BeltLayout[];
  stationLayouts: StationLayout[];
  workItemLayouts: WorkItemLayout[];
  chestLayouts: ChestLayout[];
  siloLayout: SiloLayout;
  /** Null for a line flowing south or north. */
  rowLayout: RowLayout | null;
  /** Null for a line flowing east. */
  columnLayout: ColumnLayout | null;
}

const STORAGE_SIZE: Size = { width: TANK_WIDTH, height: TANK_HEIGHT };
const PARKED_TANK_SIZE: Size = { width: PARKED_WIDTH, height: PARKED_HEIGHT };
const LARGE_SILO_SIZE: Size = { width: SILO_SIZE, height: SILO_SIZE };

/**
 * Lays one line along its flow. The last belt runs up to `siloDistance`, the distance from the start of the line to its silo or
 * platform; `lastBeltState` is the state of the belt it runs into.
 */
export function layLine({ lineWithFloor, lineAxis, namePoint, siloDistance, lastBeltState }: {
  lineWithFloor: LineWithFloor;
  lineAxis: LineAxis;
  namePoint: Point;
  siloDistance: number;
  lastBeltState: BeltState;
}): LineLayout {
  const { line }: LineWithFloor = lineWithFloor;
  const stepsOnAxis: StepOnAxis[] = placeSteps(lineWithFloor, lineAxis.flow);
  const stationLayouts: StationLayout[] = stepsOnAxis.map((stepOnAxis: StepOnAxis): StationLayout => layStation(lineWithFloor, stepOnAxis, lineAxis));
  return {
    lineNameLayout: { lineKey: line.key, text: line.name, at: namePoint },
    storageLayout: layStorageTank(lineWithFloor, lineAxis),
    parkedTankLayouts: layParkedTanks(lineWithFloor, lineAxis),
    spillLayout: laySpilledWorkItems(lineWithFloor, lineAxis),
    beltLayouts: [
      ...stepsOnAxis.map((stepOnAxis: StepOnAxis): BeltLayout => layBeltBeforeStation(line, stepOnAxis, lineAxis)),
      layLastBelt({ lineWithFloor, lineAxis, siloDistance, lastBeltState }),
    ],
    stationLayouts,
    workItemLayouts: stepsOnAxis.flatMap((stepOnAxis: StepOnAxis, index: number): WorkItemLayout[] => [
      ...layWaitingWorkItems(line, stepOnAxis, lineAxis),
      ...layWorkItemsInWork(stationLayouts[index]!),
    ]),
    chestLayouts: layExitChests(lineWithFloor, lineAxis),
    siloLayout: laySilo(lineWithFloor, lineAxis, siloDistance),
    rowLayout: layRow(lineWithFloor, lineAxis, siloDistance),
    columnLayout: layColumn(lineWithFloor, lineAxis, siloDistance),
  };
}

/** From the start of a line to its silo or platform, when its last belt is as short as it can be. */
export function shortestSiloDistance(lineWithFloor: LineWithFloor, flow: Flow): number {
  return distanceOfLastBelt(lineWithFloor, flow) + shortestLastBeltLength(lineWithFloor.line, flow);
}

/** The length of a line flowing east, its silo included: a small silo stands beside the last belt and adds nothing. */
export function rowLength(lineWithFloor: LineWithFloor): number {
  const siloDistance: number = shortestSiloDistance(lineWithFloor, Flow.East);
  return lineWithFloor.line.destination.kind === LineDestinationKind.EndsAt ? siloDistance + SILO_SIZE : siloDistance;
}

/** How far a column reaches left and right of its axis. */
export interface ColumnReach {
  left: number;
  right: number;
}

/**
 * How far the parts of a line flowing south or north reach left and right of its centre line. Its spilled items lie right of its
 * first belt, the warnings of its stations right of their machines, its exit chests and their names right of its last belt, its
 * parked tanks right of its storage or, without a storage, left of its first belt.
 */
export function columnReach(lineWithFloor: LineWithFloor): ColumnReach {
  const { line }: LineWithFloor = lineWithFloor;
  const halfWidthOfWidestMachine: number = Math.max(...line.steps.map((step: Step): number => machineWidth(step.place_count))) / 2;
  const halfWidthOfWidestPart: number = Math.max(TANK_WIDTH / 2, SILO_SIZE / 2, halfWidthOfWidestMachine);
  const hasParkedTanks: boolean = filledParkedTanks(lineWithFloor).length > 0;
  const parkedTankWidthWithPipe: number = PARKED_PIPE_LENGTH + PARKED_WIDTH;

  let parkedTanksReachLeft: number = 0;
  let parkedTanksReachRight: number = 0;
  if (hasParkedTanks && line.storage) {
    parkedTanksReachRight = TANK_WIDTH / 2 + parkedTankWidthWithPipe;
  }
  if (hasParkedTanks && !line.storage) {
    parkedTanksReachLeft = BELT_WIDTH / 2 + parkedTankWidthWithPipe;
  }
  const stationWarningsReachRight: number = halfWidthOfWidestMachine + STATION_WARNING_ROOM_WIDTH;
  const spilledWorkItemsReachRight: number = BELT_WIDTH / 2 + GAP_BESIDE_BELT + SPILL_WIDTH;
  let exitNamesReachRight: number = 0;
  if (line.exits.length > 0) {
    exitNamesReachRight = BELT_WIDTH / 2 + GAP_BESIDE_BELT + EXIT_NAME_WIDTH;
  }

  return {
    left: Math.max(halfWidthOfWidestPart, parkedTanksReachLeft),
    right: Math.max(halfWidthOfWidestPart, stationWarningsReachRight, spilledWorkItemsReachRight, exitNamesReachRight, parkedTanksReachRight),
  };
}

function layStorageTank({ line, storageFloor, takesOnlyEmail }: LineWithFloor, lineAxis: LineAxis): StorageLayout | null {
  if (!storageFloor) {
    return null;
  }
  return {
    lineKey: line.key,
    lineName: line.name,
    storageFloor,
    rect: rectOnAxis(lineAxis, STORAGE_SIZE, placeOnCentreLine(lineAxis.flow, STORAGE_SIZE, 0)),
    byEmail: takesOnlyEmail,
    nameBelow: lineAxis.flow === Flow.North,
  };
}

/** From the start of a line to its first belt: the length of its storage, if it has one. */
function distanceOfFirstBelt({ line }: LineWithFloor, flow: Flow): number {
  return line.storage ? lengthAlongFlow(flow, STORAGE_SIZE) : 0;
}

function filledParkedTanks({ parkedTanksWithWorkItems }: LineWithFloor): ParkedTankWithWorkItems[] {
  return parkedTanksWithWorkItems.filter(({ strayWorkItems }: ParkedTankWithWorkItems): boolean => strayWorkItems.length > 0);
}

/** The ground the parked tanks of a line share, and the side of each tank its pipe leaves from. */
interface ParkedTanksRoom {
  roomRect: Rect;
  pipe: ParkedTankLayout["pipe"];
}

/** Under the storage of a line flowing east, right of the storage of the others, as long as the storage. */
function roomBesideStorage(lineAxis: LineAxis): ParkedTanksRoom {
  if (lineAxis.flow === Flow.East) {
    const roomSize: Size = { width: TANK_WIDTH, height: PARKED_HEIGHT };
    const offsetFromCentreLine: number = TANK_HEIGHT / 2 + PARKED_PIPE_LENGTH_ON_ROW;
    return { roomRect: rectOnAxis(lineAxis, roomSize, { distanceFromStart: 0, offsetFromCentreLine }), pipe: PipeSide.Top };
  }
  const roomSize: Size = { width: PARKED_WIDTH, height: TANK_HEIGHT };
  const offsetFromCentreLine: number = TANK_WIDTH / 2 + PARKED_PIPE_LENGTH;
  return { roomRect: rectOnAxis(lineAxis, roomSize, { distanceFromStart: 0, offsetFromCentreLine }), pipe: PipeSide.Left };
}

/** Above the first belt of a line flowing east, left of the first belt of the others, no longer than the shortest belt. */
function roomBesideFirstBelt(lineAxis: LineAxis): ParkedTanksRoom {
  if (lineAxis.flow === Flow.East) {
    const offsetFromCentreLine: number = -(BELT_WIDTH / 2 + PARKED_PIPE_LENGTH_ON_ROW + PARKED_HEIGHT);
    return { roomRect: rectOnAxis(lineAxis, PARKED_TANK_SIZE, { distanceFromStart: 0, offsetFromCentreLine }), pipe: PipeSide.Bottom };
  }
  const offsetFromCentreLine: number = -(BELT_WIDTH / 2 + PARKED_PIPE_LENGTH + PARKED_WIDTH);
  return { roomRect: rectOnAxis(lineAxis, PARKED_TANK_SIZE, { distanceFromStart: 0, offsetFromCentreLine }), pipe: PipeSide.Right };
}

/**
 * The parked tanks of a line that hold work items, in the middle of their room: from left to right on a line flowing east, from top
 * to bottom on the others, whether they flow south or north.
 */
function layParkedTanks(lineWithFloor: LineWithFloor, lineAxis: LineAxis): ParkedTankLayout[] {
  const { line }: LineWithFloor = lineWithFloor;
  const filledParkedTanksWithWorkItems: ParkedTankWithWorkItems[] = filledParkedTanks(lineWithFloor);
  if (filledParkedTanksWithWorkItems.length === 0) {
    return [];
  }
  const { roomRect, pipe }: ParkedTanksRoom = line.storage ? roomBesideStorage(lineAxis) : roomBesideFirstBelt(lineAxis);
  const roomLength: number = lineAxis.flow === Flow.East ? roomRect.w : roomRect.h;
  const gapsLength: number = PARKED_GAP * (filledParkedTanksWithWorkItems.length - 1);
  // lean: the tanks share the room, three or more get narrow; give them rows of two if a line ever parks that many.
  const tankLength: number = Math.min(lengthAlongFlow(lineAxis.flow, PARKED_TANK_SIZE), (roomLength - gapsLength) / filledParkedTanksWithWorkItems.length);
  const firstTankOffset: number = (roomLength - tankLength * filledParkedTanksWithWorkItems.length - gapsLength) / 2;

  return filledParkedTanksWithWorkItems.map(({ parkedTank, position, strayWorkItems }: ParkedTankWithWorkItems, index: number): ParkedTankLayout => {
    const tankOffset: number = firstTankOffset + index * (tankLength + PARKED_GAP);
    let rect: Rect = { x: roomRect.x, y: roomRect.y + tankOffset, w: PARKED_WIDTH, h: tankLength };
    if (lineAxis.flow === Flow.East) {
      rect = { x: roomRect.x + tankOffset, y: roomRect.y, w: tankLength, h: PARKED_HEIGHT };
    }
    return {
      lineKey: line.key,
      lineName: line.name,
      name: parkedTank.name,
      label: parkedTank.label,
      tone: position,
      rect,
      pipe,
      workItems: strayWorkItems,
    };
  });
}

function laySpilledWorkItems(lineWithFloor: LineWithFloor, lineAxis: LineAxis): SpillLayout | null {
  const { line, spilledStrayWorkItems }: LineWithFloor = lineWithFloor;
  if (spilledStrayWorkItems.length === 0) {
    return null;
  }
  return {
    lineKey: line.key,
    lineName: line.name,
    rect: rectOnAxis(
      lineAxis,
      { width: SPILL_WIDTH, height: SPILL_HEIGHT },
      {
        distanceFromStart: distanceOfFirstBelt(lineWithFloor, lineAxis.flow),
        offsetFromCentreLine: BELT_WIDTH / 2 + GAP_BESIDE_BELT,
      },
    ),
    workItems: spilledStrayWorkItems,
  };
}

/** A step of a line with where its belt and its machine start along the flow. */
interface StepOnAxis extends StepWithFloor {
  waitingFloorWorkItems: FloorWorkItem[];
  beltDistance: number;
  beltLength: number;
  machineDistance: number;
  machineSize: Size;
}

/** On a column flowing down, the spilled items and the name of the first station, written above its machine, share the room beside the first belt. */
function shortestFirstBeltLength({ spilledStrayWorkItems }: LineWithFloor, flow: Flow): number {
  if (flow === Flow.South && spilledStrayWorkItems.length > 0) {
    return SPILL_HEIGHT + STATION_NAME_ROOM_HEIGHT;
  }
  return BELT_MIN_LENGTH;
}

/** For each step a belt then its machine, one after the other from the first belt of the line. */
function placeSteps(lineWithFloor: LineWithFloor, flow: Flow): StepOnAxis[] {
  const stepsOnAxis: StepOnAxis[] = [];
  let beltDistance: number = distanceOfFirstBelt(lineWithFloor, flow);
  for (const [stepIndex, { step, stationFloor }] of lineWithFloor.stepsWithFloor.entries()) {
    const waitingFloorWorkItems: FloorWorkItem[] = stationFloor.floor_work_items.filter((floorWorkItem: FloorWorkItem): boolean => floorWorkItem.work_item_place === WorkItemPlace.Waiting);
    let lengthOfBelt: number = beltLength(waitingFloorWorkItems.length);
    if (stepIndex === 0) {
      lengthOfBelt = Math.max(lengthOfBelt, shortestFirstBeltLength(lineWithFloor, flow));
    }
    const machineDistance: number = beltDistance + lengthOfBelt;
    const machineSize: Size = { width: machineWidth(step.place_count), height: MACHINE_HEIGHT };
    stepsOnAxis.push({ step, stationFloor, waitingFloorWorkItems, beltDistance, beltLength: lengthOfBelt, machineDistance, machineSize });
    beltDistance = machineDistance + lengthAlongFlow(flow, machineSize);
  }
  return stepsOnAxis;
}

/** From the start of a line to the end of its last station. */
function distanceOfLastBelt(lineWithFloor: LineWithFloor, flow: Flow): number {
  const lastStepOnAxis: StepOnAxis = placeSteps(lineWithFloor, flow).at(-1)!;
  return lastStepOnAxis.machineDistance + lengthAlongFlow(flow, lastStepOnAxis.machineSize);
}

/**
 * The last belt runs along the exit chests and what stands before or after them: the name of the last station and that of the
 * platform or silo on a column, the small silo of a line that feeds another on a row.
 */
function shortestLastBeltLength(line: Line, flow: Flow): number {
  if (flow !== Flow.East) {
    return STATION_NAME_ROOM_HEIGHT + line.exits.length * EXIT_SLOT_LENGTH_ON_COLUMN + PLATFORM_NAME_ROOM_HEIGHT;
  }
  if (line.exits.length === 0 && line.destination.kind === LineDestinationKind.EndsAt) {
    return OUT_BELT_MIN_LENGTH;
  }
  const smallSiloCount: number = line.destination.kind === LineDestinationKind.Feeds ? 1 : 0;
  return (line.exits.length + smallSiloCount) * EXIT_SLOT_LENGTH;
}

/** The ground of a belt: the one part of a line that is turned to run along the flow. */
function beltRect(lineAxis: LineAxis, distanceFromStart: number, lengthOfBelt: number): Rect {
  let beltSize: Size = { width: BELT_WIDTH, height: lengthOfBelt };
  if (lineAxis.flow === Flow.East) {
    beltSize = { width: lengthOfBelt, height: BELT_WIDTH };
  }
  return rectOnAxis(lineAxis, beltSize, placeOnCentreLine(lineAxis.flow, beltSize, distanceFromStart));
}

/** The point of the floor at a spot of the belt before a station. */
function pointOnBelt(lineAxis: LineAxis, { machineDistance }: StepOnAxis, beltSpot: BeltSpot): Point {
  return pointOnAxis(lineAxis, {
    distanceFromStart: machineDistance - beltSpot.distanceBeforeStation,
    offsetFromCentreLine: beltSpot.offsetFromCentreLine,
  });
}

function layBeltBeforeStation(line: Line, stepOnAxis: StepOnAxis, lineAxis: LineAxis): BeltLayout {
  const { overflow }: BeltPile = beltPile(stepOnAxis.waitingFloorWorkItems.length, stepOnAxis.beltLength);
  return {
    lineKey: line.key,
    rect: beltRect(lineAxis, stepOnAxis.beltDistance, stepOnAxis.beltLength),
    flow: lineAxis.flow,
    state: stepOnAxis.stationFloor.belt_state,
    stepLabel: stepOnAxis.step.label,
    overflow: overflow ? { at: pointOnBelt(lineAxis, stepOnAxis, overflow.beltSpot), count: overflow.count } : null,
  };
}

function layWaitingWorkItems(line: Line, stepOnAxis: StepOnAxis, lineAxis: LineAxis): WorkItemLayout[] {
  const { beltSpots }: BeltPile = beltPile(stepOnAxis.waitingFloorWorkItems.length, stepOnAxis.beltLength);
  return beltSpots.map((beltSpot: BeltSpot, index: number): WorkItemLayout => ({
    workItem: stepOnAxis.waitingFloorWorkItems[index]!,
    lineKey: line.key,
    stepLabel: stepOnAxis.step.label,
    centre: pointOnBelt(lineAxis, stepOnAxis, beltSpot),
    on: LinePart.Belt,
  }));
}

function layStation(
  { line, lineIndex }: LineWithFloor,
  { step, stationFloor, machineDistance, machineSize }: StepOnAxis,
  lineAxis: LineAxis,
): StationLayout {
  const machineRect: Rect = rectOnAxis(lineAxis, machineSize, placeOnCentreLine(lineAxis.flow, machineSize, machineDistance));
  return {
    lineKey: line.key,
    lineName: line.name,
    lineIndex,
    step,
    stationFloor,
    rect: machineRect,
    slots: stationPlaces(step.place_count, machineRect),
  };
}

function layWorkItemsInWork(stationLayout: StationLayout): WorkItemLayout[] {
  const { stationFloor, slots, step, lineKey }: StationLayout = stationLayout;
  return stationFloor.floor_work_items
    .filter((floorWorkItem: FloorWorkItem): boolean => floorWorkItem.work_item_place === WorkItemPlace.InWork)
    .slice(0, slots.length)
    .map((floorWorkItem: FloorWorkItem, index: number): WorkItemLayout => ({ workItem: floorWorkItem, lineKey, stepLabel: step.label, centre: slots[index]!, on: LinePart.Station }));
}

function layLastBelt({ lineWithFloor, lineAxis, siloDistance, lastBeltState }: {
  lineWithFloor: LineWithFloor;
  lineAxis: LineAxis;
  siloDistance: number;
  lastBeltState: BeltState;
}): BeltLayout {
  const beltDistance: number = distanceOfLastBelt(lineWithFloor, lineAxis.flow);
  return {
    lineKey: lineWithFloor.line.key,
    rect: beltRect(lineAxis, beltDistance, siloDistance - beltDistance),
    flow: lineAxis.flow,
    state: lastBeltState,
    stepLabel: null,
    overflow: null,
  };
}

/** From the last station of a line to its first exit chest. The name of a chest is under it: on a line flowing north, between the two. */
function gapBeforeFirstExitChest(flow: Flow): number {
  switch (flow) {
    case Flow.East:
      return GAP_AFTER_LAST_STATION;
    case Flow.South:
      return STATION_NAME_ROOM_HEIGHT;
    case Flow.North:
      return STATION_NAME_ROOM_HEIGHT + EXIT_NAME_ROOM_HEIGHT;
  }
}

/** The place beside the last belt of a line at one of the slots shared by its exit chests and then its small silo. */
function placeOfExitSlot(lineWithFloor: LineWithFloor, flow: Flow, slotIndex: number): PlaceOnAxis {
  const slotLength: number = flow === Flow.East ? EXIT_SLOT_LENGTH : EXIT_SLOT_LENGTH_ON_COLUMN;
  return {
    distanceFromStart: distanceOfLastBelt(lineWithFloor, flow) + gapBeforeFirstExitChest(flow) + slotIndex * slotLength,
    offsetFromCentreLine: BELT_WIDTH / 2 + GAP_BESIDE_BELT,
  };
}

function layExitChests(lineWithFloor: LineWithFloor, lineAxis: LineAxis): ChestLayout[] {
  const chestSize: Size = { width: EXIT_CHEST_SIZE, height: EXIT_CHEST_SIZE };
  return lineWithFloor.exitsWithCount.map(({ exit, workItemCount }: ExitWithCount, index: number): ChestLayout => ({
    lineKey: lineWithFloor.line.key,
    rect: rectOnAxis(lineAxis, chestSize, placeOfExitSlot(lineWithFloor, lineAxis.flow, index)),
    label: exit.name,
    exitLabel: exit.label,
    count: workItemCount,
  }));
}

function laySilo(lineWithFloor: LineWithFloor, lineAxis: LineAxis, siloDistance: number): SiloLayout {
  const { line, silo, releasedWorkItemCount }: LineWithFloor = lineWithFloor;
  if (line.destination.kind === LineDestinationKind.Feeds) {
    return laySmallSilo(lineWithFloor, lineAxis);
  }
  return {
    lineKey: line.key,
    rect: rectOnAxis(lineAxis, LARGE_SILO_SIZE, placeOnCentreLine(lineAxis.flow, LARGE_SILO_SIZE, siloDistance)),
    small: false,
    vehicle: line.ships_by,
    trackAbove: lineAxis.flow === Flow.North,
    label: line.destination.final_state,
    releasedWorkItemCount,
    silo,
  };
}

/** After the exit chests. */
function laySmallSilo(lineWithFloor: LineWithFloor, lineAxis: LineAxis): SiloLayout {
  const { line, silo }: LineWithFloor = lineWithFloor;
  const smallSiloSize: Size = { width: SMALL_SILO_SIZE, height: SMALL_SILO_SIZE };
  return {
    lineKey: line.key,
    rect: rectOnAxis(lineAxis, smallSiloSize, placeOfExitSlot(lineWithFloor, lineAxis.flow, line.exits.length)),
    small: true,
    vehicle: Shipping.Rocket,
    trackAbove: false,
    label: "closed",
    releasedWorkItemCount: silo.closed_work_item_count,
    silo,
  };
}

function layRow({ line, takesOnlyEmail }: LineWithFloor, lineAxis: LineAxis, siloDistance: number): RowLayout | null {
  if (lineAxis.flow !== Flow.East) {
    return null;
  }
  return {
    lineKey: line.key,
    y: lineAxis.centreLine,
    startX: lineAxis.startPosition,
    endX: lineAxis.startPosition + siloDistance,
    feeds: line.destination.kind === LineDestinationKind.Feeds ? line.destination.line_key : null,
    byEmail: takesOnlyEmail,
  };
}

function layColumn(lineWithFloor: LineWithFloor, lineAxis: LineAxis, siloDistance: number): ColumnLayout | null {
  const { line, takesOnlyEmail }: LineWithFloor = lineWithFloor;
  const { flow, centreLine, startPosition }: LineAxis = lineAxis;
  if (flow === Flow.East) {
    return null;
  }
  const columnLength: number = siloDistance + SILO_SIZE;
  const reach: ColumnReach = columnReach(lineWithFloor);
  const column: Omit<ColumnLayout, "top" | "bottom" | "flow"> = { lineKey: line.key, x: centreLine, left: centreLine - reach.left, right: centreLine + reach.right, byEmail: takesOnlyEmail };
  if (flow === Flow.South) {
    return { ...column, top: startPosition, bottom: startPosition + columnLength, flow: FactoryFlow.Down };
  }
  return { ...column, top: startPosition - columnLength, bottom: startPosition, flow: FactoryFlow.Up };
}
