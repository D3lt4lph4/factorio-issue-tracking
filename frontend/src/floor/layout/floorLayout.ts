// Turns the configuration and a floor snapshot into positions on the tile grid: rows per line, stations, belts, mergers, chests and item spots.
// Pure TypeScript: no drawing library, no Vue, no fetching. Lines feeding another are stacked in rows to its left, recursively.
import type { BeltState } from "../../api/generated/BeltState";
import type { Factory } from "../../api/generated/Factory";
import type { FloorItem } from "../../api/generated/FloorItem";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { Line } from "../../api/generated/Line";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { Step } from "../../api/generated/Step";
import { beltLength, beltPile } from "./beltPile";
import {
  BELT_WIDTH,
  EXIT_CHEST_SIZE,
  EXIT_SLOT,
  FLOOR_MARGIN,
  MACHINE_HEIGHT,
  MERGER_SIZE,
  OUT_BELT_MIN_LENGTH,
  RELEASED_CHEST_SIZE,
  ROW_ABOVE,
  ROW_BELOW,
} from "./floorMeasures";
import type { Point, Rect } from "./geometry";
import { type LineNode, lineTree } from "./lineTree";
import { machineWidth, stationSlots } from "./stationSlots";

export type Flow = "east" | "south" | "north";

export interface BeltLayout {
  lineKey: string;
  rect: Rect;
  flow: Flow;
  state: BeltState;
  /** The station this belt leads into; null for belts joining lines or leading out of a line. */
  stepLabel: string | null;
  overflow: { at: Point; count: number } | null;
}

export interface StationLayout {
  lineKey: string;
  lineName: string;
  step: Step;
  station: StationFloor;
  /** The machine body. */
  rect: Rect;
  /** Centres of its places, as many as the step has. */
  slots: Point[];
}

export interface ItemLayout {
  item: FloorItem;
  lineKey: string;
  stepLabel: string;
  centre: Point;
  on: "station" | "belt";
}

export interface MergerLayout {
  intoLineKey: string;
  rect: Rect;
}

export interface ChestLayout {
  kind: "released" | "exit";
  lineKey: string;
  rect: Rect;
  /** The `ends_at` state for a released chest, the exit's name for an exit chest. */
  label: string;
  count: number;
}

export interface LineNameLayout {
  lineKey: string;
  text: string;
  at: Point;
}

export interface FloorLayout {
  width: number;
  height: number;
  lineNames: LineNameLayout[];
  belts: BeltLayout[];
  stations: StationLayout[];
  items: ItemLayout[];
  mergers: MergerLayout[];
  chests: ChestLayout[];
}

const ROW_HEIGHT = ROW_ABOVE + ROW_BELOW;

function emptyStation(step: Step): StationFloor {
  return { step_label: step.label, state: "starved", belt: "moving", items: [], lacking_requirement: 0 };
}

function stationsOf(line: Line, snapshot: FloorSnapshot): StationFloor[] {
  const floor = snapshot.lines.find((candidate) => candidate.key === line.key);
  return line.steps.map(
    (step) => floor?.stations.find((station) => station.step_label === step.label) ?? emptyStation(step),
  );
}

function waitingOf(station: StationFloor): FloorItem[] {
  return station.items.filter((item) => item.place === "waiting");
}

/** Width of a line's own row, from the start of its first belt to the end of its chest or last belt. */
function rowWidth(line: Line, snapshot: FloorSnapshot): number {
  const stations = stationsOf(line, snapshot);
  const body = line.steps.reduce(
    (sum, step, index) => sum + beltLength(waitingOf(stations[index]!).length) + machineWidth(step.places),
    0,
  );
  const chest = line.destination.kind === "ends_at" ? RELEASED_CHEST_SIZE : 0;
  return body + outBeltLength(line) + chest;
}

function outBeltLength(line: Line): number {
  return Math.max(OUT_BELT_MIN_LENGTH, line.exits.length * EXIT_SLOT);
}

interface Size {
  width: number;
  height: number;
}

function sizeOf(node: LineNode, snapshot: FloorSnapshot): Size {
  const own = rowWidth(node.line, snapshot);
  if (node.feeders.length === 0) {
    return { width: own, height: ROW_HEIGHT };
  }
  const feeders = node.feeders.map((feeder) => sizeOf(feeder, snapshot));
  return {
    width: Math.max(...feeders.map((size) => size.width)) + MERGER_SIZE + own,
    height: Math.max(
      ROW_HEIGHT,
      feeders.reduce((sum, size) => sum + size.height, 0),
    ),
  };
}

class LayoutBuilder {
  readonly layout: FloorLayout = {
    width: 0,
    height: 0,
    lineNames: [],
    belts: [],
    stations: [],
    items: [],
    mergers: [],
    chests: [],
  };

  constructor(
    private readonly factory: Factory,
    private readonly snapshot: FloorSnapshot,
  ) {}

  /** The state of the first belt of a line: what the belts feeding it into the line take on. */
  private intakeState(lineKey: string): BeltState {
    const line = this.factory.lines.find((candidate) => candidate.key === lineKey);
    if (!line || line.steps.length === 0) {
      return "moving";
    }
    return stationsOf(line, this.snapshot)[0]!.belt;
  }

  /** Places a line and everything feeding it in the box starting at `left`, `top`; returns the row's centre line. */
  place(node: LineNode, left: number, top: number): number {
    const size = sizeOf(node, this.snapshot);
    if (node.feeders.length === 0) {
      const rowY = top + ROW_ABOVE;
      this.placeRow(node.line, left, rowY);
      return rowY;
    }

    const feederSizes = node.feeders.map((feeder) => sizeOf(feeder, this.snapshot));
    const block = Math.max(...feederSizes.map((feederSize) => feederSize.width));
    const stacked = feederSizes.reduce((sum, feederSize) => sum + feederSize.height, 0);
    let cursor = top + (size.height - stacked) / 2;
    const feederRows: number[] = [];
    node.feeders.forEach((feeder, index) => {
      const feederSize = feederSizes[index]!;
      feederRows.push(this.place(feeder, left + block - feederSize.width, cursor));
      cursor += feederSize.height;
    });

    const first = feederRows[0]!;
    const last = feederRows[feederRows.length - 1]!;
    // Keep belts on whole tiles: rows sit on half tiles.
    const rowY = Math.floor((first + last) / 2) + 0.5;
    const mergerX = left + block;
    const state = this.intakeState(node.line.key);
    this.layout.mergers.push({
      intoLineKey: node.line.key,
      rect: { x: mergerX, y: rowY - MERGER_SIZE / 2, w: MERGER_SIZE, h: MERGER_SIZE },
    });
    if (first < rowY) {
      this.layout.belts.push({
        lineKey: node.line.key,
        rect: { x: mergerX, y: first - BELT_WIDTH / 2, w: BELT_WIDTH, h: rowY - first },
        flow: "south",
        state,
        stepLabel: null,
        overflow: null,
      });
    }
    if (last > rowY) {
      this.layout.belts.push({
        lineKey: node.line.key,
        rect: { x: mergerX, y: rowY + BELT_WIDTH / 2, w: BELT_WIDTH, h: last - rowY },
        flow: "north",
        state,
        stepLabel: null,
        overflow: null,
      });
    }
    this.placeRow(node.line, mergerX + MERGER_SIZE, rowY);
    return rowY;
  }

  private placeRow(line: Line, left: number, rowY: number): void {
    const out = this.layout;
    out.lineNames.push({ lineKey: line.key, text: line.name, at: { x: left + 0.3, y: rowY - ROW_ABOVE + 0.3 } });
    const stations = stationsOf(line, this.snapshot);
    let x = left;

    line.steps.forEach((step, index) => {
      const station = stations[index]!;
      const waiting = waitingOf(station);
      const length = beltLength(waiting.length);
      const pile = beltPile(waiting.length, x + length, rowY, length);
      out.belts.push({
        lineKey: line.key,
        rect: { x, y: rowY - BELT_WIDTH / 2, w: length, h: BELT_WIDTH },
        flow: "east",
        state: station.belt,
        stepLabel: step.label,
        overflow: pile.overflow,
      });
      pile.spots.forEach((centre, spot) => {
        out.items.push({ item: waiting[spot]!, lineKey: line.key, stepLabel: step.label, centre, on: "belt" });
      });
      x += length;

      const width = machineWidth(step.places);
      const slots = stationSlots(step.places, x, rowY);
      out.stations.push({
        lineKey: line.key,
        lineName: line.name,
        step,
        station,
        rect: { x, y: rowY - MACHINE_HEIGHT / 2, w: width, h: MACHINE_HEIGHT },
        slots,
      });
      station.items
        .filter((item) => item.place === "in_work")
        .slice(0, slots.length)
        .forEach((item, slot) => {
          out.items.push({ item, lineKey: line.key, stepLabel: step.label, centre: slots[slot]!, on: "station" });
        });
      x += width;
    });

    const lastStationRight = x;
    const outLength = outBeltLength(line);
    const fed = line.destination.kind === "feeds" ? line.destination.line : null;
    out.belts.push({
      lineKey: line.key,
      rect: { x, y: rowY - BELT_WIDTH / 2, w: outLength, h: BELT_WIDTH },
      flow: "east",
      state: fed ? this.intakeState(fed) : "moving",
      stepLabel: null,
      overflow: null,
    });
    x += outLength;

    const exitCounts = this.snapshot.lines.find((candidate) => candidate.key === line.key)?.exits ?? [];
    line.exits.forEach((exit, index) => {
      out.chests.push({
        kind: "exit",
        lineKey: line.key,
        rect: {
          x: lastStationRight + 0.5 + index * EXIT_SLOT,
          y: rowY + BELT_WIDTH / 2 + 0.5,
          w: EXIT_CHEST_SIZE,
          h: EXIT_CHEST_SIZE,
        },
        label: exit.name,
        count: exitCounts.find((count) => count.label === exit.label)?.count ?? 0,
      });
    });

    if (line.destination.kind === "ends_at") {
      out.chests.push({
        kind: "released",
        lineKey: line.key,
        rect: {
          x,
          y: rowY - RELEASED_CHEST_SIZE / 2,
          w: RELEASED_CHEST_SIZE,
          h: RELEASED_CHEST_SIZE,
        },
        label: line.destination.state,
        count: this.snapshot.released,
      });
    }
  }
}

/** Lines ending the flow are stacked top to bottom in the order of the configuration, each with the lines feeding it on its left. */
export function layoutFloor(factory: Factory, snapshot: FloorSnapshot): FloorLayout {
  const builder = new LayoutBuilder(factory, snapshot);
  let top = FLOOR_MARGIN;
  let width = 0;
  for (const root of lineTree(factory)) {
    const size = sizeOf(root, snapshot);
    builder.place(root, FLOOR_MARGIN, top);
    top += size.height;
    width = Math.max(width, size.width);
  }
  const layout = builder.layout;
  layout.width = width + 2 * FLOOR_MARGIN;
  layout.height = top + FLOOR_MARGIN;
  return layout;
}
