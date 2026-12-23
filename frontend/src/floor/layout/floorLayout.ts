// Turns the configuration and a floor snapshot into positions on the tile grid: rows per line, storage tanks, stations, belts, mergers, exit chests, silos,
// item spots, the items spilled beside a line, the ore patches, the factories, and the tracks and platforms linking them.
// Pure TypeScript: no drawing library, no Vue, no fetching. Lines feeding another are stacked in rows to its left, recursively.
import type { BeltState } from "../../api/generated/BeltState";
import type { Factory } from "../../api/generated/Factory";
import type { FloorItem } from "../../api/generated/FloorItem";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { Line } from "../../api/generated/Line";
import type { OrePatch } from "../../api/generated/OrePatch";
import type { Silo } from "../../api/generated/Silo";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { Step } from "../../api/generated/Step";
import type { StorageFloor } from "../../api/generated/StorageFloor";
import type { StrayItem } from "../../api/generated/StrayItem";
import { beltLength, beltPile } from "./beltPile";
import {
  BELT_WIDTH,
  EXIT_CHEST_SIZE,
  EXIT_SLOT,
  FLOOR_MARGIN,
  MACHINE_HEIGHT,
  MERGER_SIZE,
  ORE_MAX_SIDE,
  ORE_MIN_SIDE,
  ORE_NAME_ROOM,
  ORE_STRIP_WIDTH,
  PARKED_GAP,
  PARKED_HEIGHT,
  PARKED_PIPE,
  PARKED_WIDTH,
  OUT_BELT_MIN_LENGTH,
  COLUMN_GAP,
  COLUMN_NAME_ROOM,
  GROUP_GAP,
  GROUP_NAME_ROOM,
  RAIL_GAP,
  FACTORY_GAP,
  MAIN_MIN_HEIGHT,
  PLATFORM_GAP,
  RAIL_WIDTH,
  ROW_ABOVE,
  ROW_BELOW,
  SILO_SIZE,
  SMALL_SILO_SIZE,
  SPILL_HEIGHT,
  SPILL_WIDTH,
  TANK_HEIGHT,
  TANK_WIDTH,
  TRACK_CLEARANCE,
  TRACK_PAST_MAIN,
  YARD_WIDTH,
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
  /** Position of the line in the configuration; picks the machine's silhouette. */
  lineIndex: number;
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

export type Side = "north" | "west" | "south";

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

/** The centre line of a line's row, from the start of its first belt to the end of its last belt, and the line it feeds. */
export interface RowLayout {
  lineKey: string;
  y: number;
  startX: number;
  endX: number;
  feeds: string | null;
  /** The line takes only work items created by e-mail. */
  byEmail: boolean;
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

/** A line's rocket silo: a large one at the end of a line that ends, a small one beside the last station of a line that feeds another. */
export interface SiloLayout {
  lineKey: string;
  rect: Rect;
  /** True for the silo of a line that feeds another. */
  small: boolean;
  /** What carries the items away: the rocket of a silo, or the train stopping at a platform. */
  vehicle: "rocket" | "train";
  /** For a platform: its track is above it (the column flows up), not under it. */
  trackAbove: boolean;
  /** The `ends_at` state of a line that ends; "closed" for a line that feeds another. */
  label: string;
  /** Everything the line ever released (closed, for a line that feeds another); what the silo shows when it has no rocket. */
  released: number;
  /** The line's rockets: the one being loaded, its items and the launched ones. */
  silo: Silo;
}

/** The track under the platforms of the lines that ship by train: the level side of a factory's track across that factory. */
export interface RailLayout {
  rect: Rect;
  /** Above the platforms of the columns that flow up, or under those of the columns that flow down. */
  side: "top" | "bottom";
  /** The lines whose platforms the track serves, left to right. */
  lineKeys: string[];
  /** Where a wagon stops for each line, in the same order: under the middle of its platform, and what its train carries so far. */
  stops: { x: number; loaded: number }[];
}

/** A line that ships by train, drawn as a column: its vertical axis, from the top of its storage or first belt to the bottom of its platform. */
export interface ColumnLayout {
  lineKey: string;
  x: number;
  top: number;
  bottom: number;
  /** The line takes only work items created by e-mail. */
  byEmail: boolean;
  /** Down: the storage on top and the platform at the bottom. Up: the other way round. */
  flow: "down" | "up";
}

/** The columns of consecutive lines naming the same group, under its name. */
export interface GroupLayout {
  name: string;
  /** Around the group's columns. */
  rect: Rect;
  /** Where its name is written: at the top left of a group flowing down, at the bottom left of one flowing up. */
  nameAt: Point;
}

/** The work items that fell off a line (its category, none of its labels), on the ground below its first belt; only when there are some. */
export interface SpillLayout {
  lineKey: string;
  lineName: string;
  rect: Rect;
  items: StrayItem[];
}

/** One ore patch on the strip left of the floor: the open work items on no line of one subgroup or project. */
export interface OreLayout {
  patch: OrePatch;
  /** A square whose side grows with the patch's count. */
  rect: Rect;
}

/** A line's storage: a tank on its row before the first belt, after the merger where feeders join. */
export interface StorageLayout {
  lineKey: string;
  lineName: string;
  storage: StorageFloor;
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
  /** The position of the tank among those of its line; picks the colour of its bands. */
  tone: number;
  rect: Rect;
  /** The side of the tank its pipe leaves from, towards the storage of the line or, without one, its first belt. */
  pipe: "left" | "right" | "top" | "bottom";
  items: StrayItem[];
}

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

/** A platform built beside a track inside a factory, where its trains stop away from the platforms of the columns. */
export interface StationPlatformLayout {
  factory: FactoryLayout["kind"];
  rect: Rect;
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
  rows: RowLayout[];
  belts: BeltLayout[];
  junctions: BeltJunctionLayout[];
  stations: StationLayout[];
  items: ItemLayout[];
  mergers: MergerLayout[];
  chests: ChestLayout[];
  silos: SiloLayout[];
  rails: RailLayout[];
  columns: ColumnLayout[];
  groups: GroupLayout[];
  storages: StorageLayout[];
  spills: SpillLayout[];
  parkedTanks: ParkedTankLayout[];
  ores: OreLayout[];
  /** The main factory first, then the columns flowing up, then those flowing down. */
  factories: FactoryLayout[];
  /** One track per pair of factories: three with three factories, one with two, none with one. */
  tracks: TrackLayout[];
  /** The platforms built for the trains inside the factories. */
  stationPlatforms: StationPlatformLayout[];
  /** The ground everything stands on, the factories and the tracks; it may start left of or above the factories. */
  bounds: Rect;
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

/** The line's storage as the snapshot gives it, or empty when the snapshot has none for a line configured with one; null without one. */
function storageOf(line: Line, snapshot: FloorSnapshot): StorageFloor | null {
  if (!line.storage) {
    return null;
  }
  const floor = snapshot.lines.find((candidate) => candidate.key === line.key);
  const { name, label, capacity } = line.storage;
  return floor?.storage ?? { name, label, capacity, count: 0, overflowing: false, items: [] };
}

function waitingOf(station: StationFloor): FloorItem[] {
  return station.items.filter((item) => item.place === "waiting");
}

/** Width of a line's own row, from the start of its first belt to the end of its silo or last belt. */
function rowWidth(line: Line, snapshot: FloorSnapshot): number {
  const stations = stationsOf(line, snapshot);
  const body = line.steps.reduce(
    (sum, step, index) => sum + beltLength(waitingOf(stations[index]!).length) + machineWidth(step.places),
    0,
  );
  const silo = line.destination.kind === "ends_at" ? SILO_SIZE : 0;
  const tank = line.storage ? TANK_WIDTH : 0;
  return tank + body + outBeltLength(line) + silo;
}

/** The belt after the last station runs along the exit chests and, on a line that feeds another, its small silo. */
function outBeltLength(line: Line): number {
  const slots = line.exits.length + (line.destination.kind === "feeds" ? 1 : 0);
  return Math.max(OUT_BELT_MIN_LENGTH, slots * EXIT_SLOT);
}

/** The side of an ore patch, in tiles: it grows with the square root of the count, so the area follows the count. */
function oreSide(count: number): number {
  return Math.min(ORE_MAX_SIDE, Math.max(ORE_MIN_SIDE, 1 + Math.sqrt(count) / 4));
}

const NO_SILO: Silo = { loading: null, loading_items: [], launched: [], total: 0 };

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
    rows: [],
    belts: [],
    junctions: [],
    stations: [],
    items: [],
    mergers: [],
    chests: [],
    silos: [],
    rails: [],
    columns: [],
    groups: [],
    storages: [],
    spills: [],
    parkedTanks: [],
    ores: [],
    factories: [],
    tracks: [],
    stationPlatforms: [],
    bounds: { x: 0, y: 0, w: 0, h: 0 },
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
    const inlets: Side[] = [];
    if (first < rowY) {
      inlets.push("north");
    }
    if (feederRows.includes(rowY)) {
      inlets.push("west");
    }
    if (last > rowY) {
      inlets.push("south");
    }
    this.layout.mergers.push({
      intoLineKey: node.line.key,
      rect: { x: mergerX, y: rowY - MERGER_SIZE / 2, w: MERGER_SIZE, h: MERGER_SIZE },
      inlets,
      state,
    });
    const tile = (y: number): Rect => ({ x: mergerX, y: y - BELT_WIDTH / 2, w: BELT_WIDTH, h: BELT_WIDTH });
    const collector = (from: number, to: number, flow: "south" | "north") => {
      if (to > from) {
        this.layout.belts.push({
          lineKey: node.line.key,
          rect: { x: mergerX, y: from, w: BELT_WIDTH, h: to - from },
          flow,
          state,
          stepLabel: null,
          overflow: null,
        });
      }
    };
    if (first < rowY) {
      this.layout.junctions.push({ lineKey: node.line.key, kind: "corner", rect: tile(first), turn: "south", state });
      collector(first + BELT_WIDTH / 2, rowY - MERGER_SIZE / 2, "south");
    }
    if (last > rowY) {
      this.layout.junctions.push({ lineKey: node.line.key, kind: "corner", rect: tile(last), turn: "north", state });
      collector(rowY + MERGER_SIZE / 2, last - BELT_WIDTH / 2, "north");
    }
    for (const row of feederRows) {
      if (row !== first && row !== last && row !== rowY) {
        this.layout.junctions.push({
          lineKey: node.line.key,
          kind: "tee",
          rect: tile(row),
          turn: row < rowY ? "south" : "north",
          state,
        });
      }
    }
    this.placeRow(node.line, mergerX + MERGER_SIZE, rowY);
    return rowY;
  }

  private placeRow(line: Line, left: number, rowY: number): void {
    const out = this.layout;
    const lineIndex = this.factory.lines.indexOf(line);
    out.lineNames.push({ lineKey: line.key, text: line.name, at: { x: left + 0.3, y: rowY - ROW_ABOVE + 0.3 } });
    const stations = stationsOf(line, this.snapshot);
    let x = left;

    const storage = storageOf(line, this.snapshot);
    if (storage) {
      out.storages.push({
        lineKey: line.key,
        lineName: line.name,
        storage,
        rect: { x, y: rowY - TANK_HEIGHT / 2, w: TANK_WIDTH, h: TANK_HEIGHT },
        byEmail: line.only?.by_email === true,
        nameBelow: false,
      });
      x += TANK_WIDTH;
    }

    const lineFloor = this.snapshot.lines.find((candidate) => candidate.key === line.key);
    // Under the storage, sharing its width; without one, above the first belt, no longer than the shortest belt.
    if (storage) {
      this.placeParked(line, { x: left, y: rowY + TANK_HEIGHT / 2 + PARKED_PIPE / 2 }, "x", TANK_WIDTH, "top");
    } else {
      this.placeParked(line, { x: left, y: rowY - BELT_WIDTH / 2 - PARKED_PIPE / 2 - PARKED_HEIGHT }, "x", PARKED_WIDTH, "bottom");
    }
    const spilled = lineFloor?.spilled ?? [];
    if (spilled.length > 0) {
      out.spills.push({
        lineKey: line.key,
        lineName: line.name,
        rect: { x, y: rowY + BELT_WIDTH / 2 + 0.5, w: SPILL_WIDTH, h: SPILL_HEIGHT },
        items: spilled,
      });
    }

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
        lineIndex,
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
    out.rows.push({ lineKey: line.key, y: rowY, startX: left, endX: x, feeds: fed, byEmail: line.only?.by_email === true });

    const exitCounts = lineFloor?.exits ?? [];
    line.exits.forEach((exit, index) => {
      out.chests.push({
        lineKey: line.key,
        rect: {
          x: lastStationRight + 0.5 + index * EXIT_SLOT,
          y: rowY + BELT_WIDTH / 2 + 0.5,
          w: EXIT_CHEST_SIZE,
          h: EXIT_CHEST_SIZE,
        },
        label: exit.name,
        exitLabel: exit.label,
        count: exitCounts.find((count) => count.label === exit.label)?.count ?? 0,
      });
    });

    const silo = lineFloor?.silo ?? NO_SILO;
    if (line.destination.kind === "ends_at") {
      out.silos.push({
        lineKey: line.key,
        rect: { x, y: rowY - SILO_SIZE / 2, w: SILO_SIZE, h: SILO_SIZE },
        small: false,
        vehicle: "rocket",
        trackAbove: false,
        label: line.destination.state,
        released: lineFloor?.released ?? 0,
        silo,
      });
    } else {
      out.silos.push({
        lineKey: line.key,
        rect: {
          x: lastStationRight + 0.5 + line.exits.length * EXIT_SLOT,
          y: rowY + BELT_WIDTH / 2 + 0.5,
          w: SMALL_SILO_SIZE,
          h: SMALL_SILO_SIZE,
        },
        small: true,
        vehicle: "rocket",
        trackAbove: false,
        label: "closed",
        released: silo.total,
        silo,
      });
    }
  }

  /** The parked tanks of a line that hold work items, each with its position among all the tanks of the line. */
  private parkedOf(line: Line): { name: string; label: string; tone: number; items: StrayItem[] }[] {
    const floor = this.snapshot.lines.find((candidate) => candidate.key === line.key);
    return line.parked
      .map((tank, tone) => ({ ...tank, tone, items: floor?.parked.find((candidate) => candidate.label === tank.label)?.items ?? [] }))
      .filter((tank) => tank.items.length > 0);
  }

  /**
   * Lays the parked tanks of a line that hold work items one after the other along `along`, from `at`, centred in `room`: side by side
   * on a row, one above the other on a column.
   */
  private placeParked(line: Line, at: Point, along: "x" | "y", room: number, pipe: ParkedTankLayout["pipe"]): void {
    const tanks = this.parkedOf(line);
    // lean: the tanks share the room, three or more get narrow; give them rows of two if a line ever parks that many.
    const each = Math.min(along === "x" ? PARKED_WIDTH : PARKED_HEIGHT, (room - PARKED_GAP * (tanks.length - 1)) / tanks.length);
    const first = (room - each * tanks.length - PARKED_GAP * (tanks.length - 1)) / 2;
    tanks.forEach((tank, index) => {
      const offset = first + index * (each + PARKED_GAP);
      this.layout.parkedTanks.push({
        lineKey: line.key,
        lineName: line.name,
        name: tank.name,
        label: tank.label,
        tone: tank.tone,
        rect:
          along === "x"
            ? { x: at.x + offset, y: at.y, w: each, h: PARKED_HEIGHT }
            : { x: at.x, y: at.y + offset, w: PARKED_WIDTH, h: each },
        pipe,
        items: tank.items,
      });
    });
  }

  /**
   * Half the width a column needs left of its axis, and what it needs right of it: its spilled items lie right of its first belt,
   * its parked tanks right of its storage or, without a storage, left of its first belt.
   */
  columnHalves(line: Line): { left: number; right: number } {
    const half = Math.max(TANK_WIDTH, SILO_SIZE, ...line.steps.map((step) => machineWidth(step.places))) / 2;
    const parked = this.parkedOf(line).length > 0 ? PARKED_PIPE + PARKED_WIDTH : 0;
    return {
      left: Math.max(half, line.storage ? 0 : parked && BELT_WIDTH / 2 + parked),
      right: Math.max(half, BELT_WIDTH / 2 + 0.5 + SPILL_WIDTH, line.storage ? parked && TANK_WIDTH / 2 + parked : 0),
    };
  }

  /** How tall a column is from the top of its storage (or first belt) to the end of its shortest last belt. */
  columnBody(line: Line): number {
    const stations = stationsOf(line, this.snapshot);
    return (
      (line.storage ? TANK_HEIGHT : 0) +
      line.steps.reduce((sum, _, index) => sum + beltLength(waitingOf(stations[index]!).length) + MACHINE_HEIGHT, 0) +
      OUT_BELT_MIN_LENGTH
    );
  }

  /**
   * Places a line that ships by train as a column on the vertical axis `axis`, along its flow: its storage starting at `start`
   * (its top when the column flows down, its bottom when it flows up), then for each step a belt and its station, then a last
   * belt to its platform, whose top is `platformTop`.
   */
  placeColumn(line: Line, axis: number, start: number, platformTop: number, nameAt: Point, flow: "down" | "up"): void {
    const out = this.layout;
    const down = flow === "down";
    const lineIndex = this.factory.lines.indexOf(line);
    const byEmail = line.only?.by_email === true;
    const stations = stationsOf(line, this.snapshot);
    const lineFloor = this.snapshot.lines.find((candidate) => candidate.key === line.key);
    out.lineNames.push({ lineKey: line.key, text: line.name, at: nameAt });
    // Where the next piece starts, along the flow; `take` gives the top of a piece `length` tall and moves on.
    let edge = start;
    const take = (length: number): number => {
      const top = down ? edge : edge - length;
      edge += down ? length : -length;
      return top;
    };

    const storage = storageOf(line, this.snapshot);
    if (storage) {
      out.storages.push({
        lineKey: line.key,
        lineName: line.name,
        storage,
        rect: { x: axis - TANK_WIDTH / 2, y: take(TANK_HEIGHT), w: TANK_WIDTH, h: TANK_HEIGHT },
        byEmail,
        nameBelow: !down,
      });
    }
    // Beside the storage, sharing its height; without one, left of the first belt, no longer than the shortest belt.
    if (storage) {
      this.placeParked(line, { x: axis + TANK_WIDTH / 2 + PARKED_PIPE, y: down ? start : start - TANK_HEIGHT }, "y", TANK_HEIGHT, "left");
    } else {
      const x = axis - BELT_WIDTH / 2 - PARKED_PIPE - PARKED_WIDTH;
      this.placeParked(line, { x, y: down ? start : start - PARKED_HEIGHT }, "y", PARKED_HEIGHT, "right");
    }

    const spilled = lineFloor?.spilled ?? [];
    if (spilled.length > 0) {
      out.spills.push({
        lineKey: line.key,
        lineName: line.name,
        rect: { x: axis + BELT_WIDTH / 2 + 0.5, y: down ? edge : edge - SPILL_HEIGHT, w: SPILL_WIDTH, h: SPILL_HEIGHT },
        items: spilled,
      });
    }

    const belt = (top: number, length: number, state: BeltState, stepLabel: string | null, overflow: BeltLayout["overflow"]) =>
      out.belts.push({
        lineKey: line.key,
        rect: { x: axis - BELT_WIDTH / 2, y: top, w: BELT_WIDTH, h: length },
        flow: down ? "south" : "north",
        state,
        stepLabel,
        overflow,
      });

    line.steps.forEach((step, index) => {
      const station = stations[index]!;
      const waiting = waitingOf(station);
      const length = beltLength(waiting.length);
      const beltTop = take(length);
      // The side of the belt the station is on, and the pile of a belt flowing east turned to lie along this one from there.
      const entrance = down ? beltTop + length : beltTop;
      const pile = beltPile(waiting.length, entrance, axis, length);
      const turned = (point: Point): Point => ({ x: point.y, y: down ? point.x : 2 * entrance - point.x });
      belt(beltTop, length, station.belt, step.label, pile.overflow && { at: turned(pile.overflow.at), count: pile.overflow.count });
      pile.spots.forEach((centre, spot) => {
        out.items.push({ item: waiting[spot]!, lineKey: line.key, stepLabel: step.label, centre: turned(centre), on: "belt" });
      });

      const width = machineWidth(step.places);
      const stationTop = take(MACHINE_HEIGHT);
      const slots = stationSlots(step.places, axis - width / 2, stationTop + MACHINE_HEIGHT / 2);
      out.stations.push({
        lineKey: line.key,
        lineName: line.name,
        lineIndex,
        step,
        station,
        rect: { x: axis - width / 2, y: stationTop, w: width, h: MACHINE_HEIGHT },
        slots,
      });
      station.items
        .filter((item) => item.place === "in_work")
        .slice(0, slots.length)
        .forEach((item, slot) => {
          out.items.push({ item, lineKey: line.key, stepLabel: step.label, centre: slots[slot]!, on: "station" });
        });
    });

    if (down) {
      belt(edge, platformTop - edge, "moving", null, null);
    } else {
      belt(platformTop + SILO_SIZE, edge - platformTop - SILO_SIZE, "moving", null, null);
    }
    out.silos.push({
      lineKey: line.key,
      rect: { x: axis - SILO_SIZE / 2, y: platformTop, w: SILO_SIZE, h: SILO_SIZE },
      small: false,
      vehicle: "train",
      trackAbove: !down,
      label: line.destination.kind === "ends_at" ? line.destination.state : "closed",
      released: lineFloor?.released ?? 0,
      silo: lineFloor?.silo ?? NO_SILO,
    });
    out.columns.push({
      lineKey: line.key,
      x: axis,
      top: down ? start : platformTop,
      bottom: down ? platformTop + SILO_SIZE : start,
      byEmail,
      flow,
    });
  }

  /** The ore patches, the largest first, stacked top to bottom on the strip left of the lines; returns where the stack ends. */
  placeOre(top: number): number {
    let y = top + ORE_NAME_ROOM;
    for (const patch of this.snapshot.ore ?? []) {
      const side = oreSide(patch.count);
      this.layout.ores.push({ patch, rect: { x: FLOOR_MARGIN, y, w: side, h: side } });
      y += side + ORE_NAME_ROOM;
    }
    return y - ORE_NAME_ROOM;
  }
}

/** The corners without those that turn nothing: two at one place, or the middle one of three on one line. */
function turningCorners(corners: Point[]): Point[] {
  const kept = [...corners];
  const useless = (point: Point, index: number) => {
    const before = kept[(index + kept.length - 1) % kept.length]!;
    const after = kept[(index + 1) % kept.length]!;
    return (
      (before.x === point.x && before.y === point.y) ||
      (before.x === point.x && point.x === after.x) ||
      (before.y === point.y && point.y === after.y)
    );
  };
  for (let index = kept.findIndex(useless); index >= 0; index = kept.findIndex(useless)) {
    kept.splice(index, 1);
  }
  return kept;
}

/** The track of a column factory under its platforms, before it is known how far it runs. */
interface PlatformRail {
  y: number;
  lines: Line[];
  stops: { x: number; loaded: number }[];
}

/**
 * Lays one track per pair of factories, each running through both by gates in their walls, with the platforms built for it and the
 * rails under the column platforms. The tracks never cross. In a yard, a track runs upright along the factory's east side with its
 * platform west of it: the main factory has one such line for its two tracks, and the column factories, one above the other, share theirs.
 */
function layTracks(layout: FloorLayout, up: PlatformRail | null, down: PlatformRail | null): void {
  const rectOf = (kind: FactoryLayout["kind"]) => layout.factories.find((each) => each.kind === kind)?.rect;
  const main = rectOf("main");
  const upper = rectOf("up");
  const lower = rectOf("down");
  const yardX = (rect: Rect) => rect.x + rect.w - FLOOR_MARGIN - RAIL_WIDTH / 2;
  const past = (rect: Rect) => rect.x + rect.w + TRACK_CLEARANCE;
  const centreOf = (rail: PlatformRail) => rail.y + RAIL_WIDTH / 2;
  const turnPastMain = main && main.x + main.w + TRACK_PAST_MAIN;

  /** The stop in a yard, at the middle of the upright part of a track inside a factory, and the platform built beside it. */
  const yardStop = (factory: FactoryLayout["kind"], x: number, from: number, to: number): TrackStop => {
    const at = { x, y: (from + to) / 2 };
    layout.stationPlatforms.push({
      factory,
      rect: { x: x - RAIL_WIDTH / 2 - PLATFORM_GAP - SILO_SIZE, y: at.y - SILO_SIZE / 2, w: SILO_SIZE, h: SILO_SIZE },
    });
    return { factory, at };
  };
  const columnStop = (factory: "up" | "down", rail: PlatformRail): TrackStop => ({
    factory,
    at: { x: (rail.stops[0]!.x + rail.stops[rail.stops.length - 1]!.x) / 2, y: centreOf(rail) },
  });
  const addTrack = (between: TrackLayout["between"], corners: Point[], stops: TrackLayout["stops"]) =>
    layout.tracks.push({ between, corners: turningCorners(corners), stops });

  if (main && upper && up) {
    const a = yardX(main);
    const g = turnPastMain!;
    const m1 = main.y + Math.floor(main.h / 2) - 2;
    const railUp = centreOf(up);
    const right = past(upper);
    const north = Math.min(main.y, upper.y) - TRACK_CLEARANCE;
    addTrack(
      ["main", "up"],
      [{ x: a, y: m1 }, { x: g, y: m1 }, { x: g, y: railUp }, { x: right, y: railUp }, { x: right, y: north }, { x: a, y: north }],
      [yardStop("main", a, main.y, m1), columnStop("up", up)],
    );
  }
  if (main && lower && down) {
    const a = yardX(main);
    const g = turnPastMain!;
    const m2 = main.y + Math.ceil(main.h / 2) + 2;
    const railDown = centreOf(down);
    const right = past(lower);
    const south = Math.max(main.y + main.h, lower.y + lower.h) + TRACK_CLEARANCE;
    addTrack(
      ["main", "down"],
      [{ x: a, y: m2 }, { x: a, y: south }, { x: right, y: south }, { x: right, y: railDown }, { x: g, y: railDown }, { x: g, y: m2 }],
      [yardStop("main", a, m2, main.y + main.h), columnStop("down", down)],
    );
  }
  if (upper && lower && up && down) {
    const e = yardX(upper);
    const u1 = centreOf(up) + TRACK_CLEARANCE;
    const d1 = centreOf(down) - TRACK_CLEARANCE;
    const right = Math.max(past(upper), past(lower));
    addTrack(
      ["up", "down"],
      [{ x: e, y: u1 }, { x: right, y: u1 }, { x: right, y: d1 }, { x: e, y: d1 }],
      [yardStop("up", e, u1, upper.y + upper.h), yardStop("down", e, lower.y, d1)],
    );
  }

  for (const [rail, rect, side] of [
    [up, upper, "top"],
    [down, lower, "bottom"],
  ] as const) {
    if (rail && rect) {
      const left = turnPastMain ?? rect.x - TRACK_CLEARANCE;
      layout.rails.push({
        rect: { x: left, y: rail.y, w: past(rect) - left, h: RAIL_WIDTH },
        side,
        lineKeys: rail.lines.map((line) => line.key),
        stops: rail.stops,
      });
    }
  }
}

/** The smallest rectangle around the factories, the rails and the ground of the tracks. */
function groundBounds(layout: FloorLayout): Rect {
  const rects = [
    ...layout.factories.map((each) => each.rect),
    ...layout.rails.map((each) => each.rect),
    ...layout.tracks.flatMap((track) =>
      track.corners.map(({ x, y }) => ({ x: x - RAIL_WIDTH / 2, y: y - RAIL_WIDTH / 2, w: RAIL_WIDTH, h: RAIL_WIDTH })),
    ),
  ];
  if (rects.length === 0) {
    return { x: 0, y: 0, w: 0, h: 0 };
  }
  const x = Math.min(...rects.map((rect) => rect.x));
  const y = Math.min(...rects.map((rect) => rect.y));
  return { x, y, w: Math.max(...rects.map((rect) => rect.x + rect.w)) - x, h: Math.max(...rects.map((rect) => rect.y + rect.h)) - y };
}

/**
 * The floor holds up to three factories far apart, each pair linked by a closed track. In the main one, on the left, the lines ending the flow are
 * stacked top to bottom in the order of the configuration, each with the lines feeding it on its left; when there is ore, its
 * patches take a strip left of all the lines. The lines that ship by train are columns side by side in the order of the
 * configuration, the columns of one group together around its name, in two factories right of the main one: those that flow up
 * in the upper one, their platforms level under the track along its top; those that flow down in the lower one, their platforms
 * level on the track along its bottom. The shorter of the main factory and of the two others together is centred on the other.
 * A factory that a track enters away from its column platforms is widened by a yard on its east side.
 */
export function layoutFloor(factory: Factory, snapshot: FloorSnapshot): FloorLayout {
  const builder = new LayoutBuilder(factory, snapshot);
  const layout = builder.layout;
  const strip = (snapshot.ore ?? []).length > 0 ? ORE_STRIP_WIDTH : 0;
  const roots = lineTree(factory);
  const isColumn = (root: LineNode) =>
    root.line.ships_by === "train" && root.line.destination.kind === "ends_at" && root.feeders.length === 0 && root.line.exits.length === 0;
  const columns = roots.filter(isColumn).map((root) => root.line);
  const flowingUp = columns.filter((line) => line.flows === "up");
  const flowingDown = columns.filter((line) => line.flows !== "up");

  /**
   * Stands `lines` side by side from `left`, the consecutive ones of one group in a frame from `frameTop` to `frameBottom`;
   * `placeOne` places a column on its axis. Returns the width they take and where a wagon stops for each.
   */
  const stand = (
    lines: Line[],
    left: number,
    frameTop: number,
    frameBottom: number,
    nameY: number,
    placeOne: (line: Line, axis: number, nameX: number) => void,
  ): { width: number; stops: { x: number; loaded: number }[] } => {
    const stops: { x: number; loaded: number }[] = [];
    let x = left;
    let group: { name: string | null; from: number } | null = null;
    const closeGroup = (to: number) => {
      if (group && group.name !== null) {
        layout.groups.push({
          name: group.name,
          rect: { x: group.from, y: frameTop, w: to - group.from, h: frameBottom - frameTop },
          nameAt: { x: group.from + 0.4, y: nameY },
        });
      }
    };
    lines.forEach((line, index) => {
      if (!group || group.name !== line.group) {
        closeGroup(x);
        x += index === 0 ? 0 : GROUP_GAP;
        group = { name: line.group, from: x };
        x += 0.5;
      } else {
        x += COLUMN_GAP;
      }
      const halves = builder.columnHalves(line);
      // Rows and belts sit on whole tiles: the axis is on a half tile.
      const axis = Math.ceil(x + halves.left) + 0.5;
      placeOne(line, axis, axis - halves.left + 0.1);
      stops.push({ x: axis, loaded: snapshot.lines.find((floor) => floor.key === line.key)?.silo.loading?.count ?? 0 });
      x = axis + halves.right;
    });
    x += 0.5;
    closeGroup(x);
    return { width: x - left, stops };
  };

  // The heights of the factories are known before anything is placed, so that the shorter side can be centred on the taller one.
  const others = roots.filter((each) => !isColumn(each));
  const sizes = others.map((root) => sizeOf(root, snapshot));
  const ore = snapshot.ore ?? [];
  const hasMain = others.length > 0 || ore.length > 0;
  const linesHeight = sizes.reduce((sum, size) => sum + size.height, 0);
  const oreHeight = ore.reduce((sum, patch) => sum + oreSide(patch.count) + ORE_NAME_ROOM, 0);
  const mainWidth = hasMain ? 2 * FLOOR_MARGIN + strip + Math.max(0, ...sizes.map((size) => size.width)) : 0;
  // A main factory with tracks holds a yard east of its content, and is tall enough for it; its content stays at the top.
  const mainHasYard = hasMain && columns.length > 0;
  const mainHeight = hasMain ? Math.max(2 * FLOOR_MARGIN + Math.max(linesHeight, oreHeight), mainHasYard ? MAIN_MIN_HEIGHT : 0) : 0;
  const mainOuterWidth = mainWidth + (mainHasYard ? YARD_WIDTH : 0);
  // A column factory holds its track, its platforms, its columns and their names, whichever way they flow.
  const columnsHeight = (lines: Line[]) =>
    lines.length === 0
      ? 0
      : 2 * FLOOR_MARGIN +
        RAIL_WIDTH +
        RAIL_GAP +
        SILO_SIZE +
        Math.max(...lines.map((line) => builder.columnBody(line))) +
        COLUMN_NAME_ROOM +
        GROUP_NAME_ROOM;
  const upHeight = columnsHeight(flowingUp);
  const downHeight = columnsHeight(flowingDown);
  const downOffset = upHeight > 0 ? Math.ceil(upHeight) + FACTORY_GAP : 0;
  const stackHeight = downHeight > 0 ? downOffset + downHeight : upHeight;
  const mainTop = Math.max(0, Math.round((stackHeight - mainHeight) / 2));
  const stackTop = Math.max(0, Math.round((mainHeight - stackHeight) / 2));

  if (hasMain) {
    let top = mainTop + FLOOR_MARGIN;
    others.forEach((root, index) => {
      builder.place(root, FLOOR_MARGIN + strip, top);
      top += sizes[index]!.height;
    });
    builder.placeOre(mainTop + FLOOR_MARGIN);
    const columnKeys = new Set(columns.map((line) => line.key));
    layout.factories.push({
      kind: "main",
      name: "Main",
      rect: { x: 0, y: mainTop, w: mainOuterWidth, h: mainHeight },
      lineKeys: factory.lines.map((line) => line.key).filter((key) => !columnKeys.has(key)),
    });
  }

  const columnsLeft = hasMain ? Math.ceil(mainOuterWidth) + FACTORY_GAP : 0;
  let up: PlatformRail | null = null;
  let down: PlatformRail | null = null;
  const columnFactories: { kind: "up" | "down"; lines: Line[]; y: number; width: number; height: number }[] = [];

  if (flowingUp.length > 0) {
    // The track, the platforms under it, the columns down to their storages, level at the bottom, then their names.
    const railY = stackTop + FLOOR_MARGIN;
    const platformTop = railY + RAIL_WIDTH + RAIL_GAP;
    const storageBottom = platformTop + SILO_SIZE + Math.max(...flowingUp.map((line) => builder.columnBody(line)));
    const bandBottom = storageBottom + COLUMN_NAME_ROOM + GROUP_NAME_ROOM;
    const { width, stops } = stand(
      flowingUp,
      columnsLeft + FLOOR_MARGIN,
      platformTop - 0.1,
      bandBottom - 0.25,
      bandBottom - GROUP_NAME_ROOM,
      (line, axis, nameX) => builder.placeColumn(line, axis, storageBottom, platformTop, { x: nameX, y: storageBottom + 0.85 }, "up"),
    );
    up = { y: railY, lines: flowingUp, stops };
    columnFactories.push({ kind: "up", lines: flowingUp, y: stackTop, width, height: upHeight });
  }

  if (flowingDown.length > 0) {
    // Their names, the columns, the platforms, then the track.
    const factoryTop = stackTop + downOffset;
    const top = factoryTop + FLOOR_MARGIN;
    const columnTop = top + GROUP_NAME_ROOM + COLUMN_NAME_ROOM;
    const platformTop = columnTop + Math.max(...flowingDown.map((line) => builder.columnBody(line)));
    const railY = platformTop + SILO_SIZE + RAIL_GAP;
    const { width, stops } = stand(
      flowingDown,
      columnsLeft + FLOOR_MARGIN,
      top + 0.25,
      platformTop + SILO_SIZE + 0.1,
      top + 0.5,
      (line, axis, nameX) =>
        builder.placeColumn(line, axis, columnTop, platformTop, { x: nameX, y: top + GROUP_NAME_ROOM + 0.2 }, "down"),
    );
    down = { y: railY, lines: flowingDown, stops };
    columnFactories.push({ kind: "down", lines: flowingDown, y: factoryTop, width, height: downHeight });
  }

  // Two column factories share a track through their yards: they are as wide as the wider one, plus the yard.
  const bothColumns = columnFactories.length === 2;
  const widest = Math.max(0, ...columnFactories.map((each) => each.width));
  for (const { kind, lines, y, width, height } of columnFactories) {
    layout.factories.push({
      kind,
      name: lines[0]!.group ?? "By train",
      rect: { x: columnsLeft, y, w: (bothColumns ? widest + YARD_WIDTH : width) + 2 * FLOOR_MARGIN, h: height },
      lineKeys: lines.map((line) => line.key),
    });
  }

  layout.width = Math.max(0, ...layout.factories.map((each) => each.rect.x + each.rect.w));
  layout.height = Math.max(0, ...layout.factories.map((each) => each.rect.y + each.rect.h));
  layTracks(layout, up, down);
  layout.bounds = groundBounds(layout);
  return layout;
}
