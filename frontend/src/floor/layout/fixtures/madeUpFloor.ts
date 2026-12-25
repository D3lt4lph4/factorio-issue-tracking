// Builds a floor for the tests from lines described in a few words: its configuration, and the floor snapshot the back end would send for it,
// with one entry per line, station, exit and parked tank.
import type { Factory } from "../../../api/generated/Factory";
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorItem } from "../../../api/generated/FloorItem";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import type { Line } from "../../../api/generated/Line";
import type { LineFloor } from "../../../api/generated/LineFloor";
import type { OrePatch } from "../../../api/generated/OrePatch";
import type { Shipping } from "../../../api/generated/Shipping";
import type { StationFloor } from "../../../api/generated/StationFloor";
import type { StorageFloor } from "../../../api/generated/StorageFloor";
import type { StoredItem } from "../../../api/generated/StoredItem";
import type { StrayItem } from "../../../api/generated/StrayItem";

/** A line of a made-up floor, with how many work items stand at each of its parts. */
export interface MadeUpLine {
  key: string;
  /** Per step: its places, and how many work items are at it. */
  steps: { places: number; itemCount: number }[];
  /** The line it feeds; it ends when absent. */
  feeds?: string;
  /** By an exit of each of these names, 3 work items left the line, then 4, then 5... */
  exitNames?: string[];
  storage?: { capacity: number | null; itemCount: number };
  /** How many work items each parked tank holds, in the order of the tanks. */
  parkedItemCounts?: number[];
  spilledItemCount?: number;
  /** Which factory of columns it stands in; it is a row of the main factory when absent. */
  column?: "down" | "up";
  /** When absent, a column ships by train and a row by rocket. */
  shipsBy?: Shipping;
  group?: string;
  byEmail?: boolean;
  /** What the rocket or train being loaded carries; none is loading when absent. */
  loadingCount?: number;
}

export const MAIN_FACTORY: Factory = { name: "Main", zone: { column_number: 1, row_number: 1 }, flows: "right" };
export const COLUMN_FACTORIES: Record<"down" | "up", Factory> = {
  up: { name: "From clients", zone: { column_number: 2, row_number: 1 }, flows: "up" },
  down: { name: "From us", zone: { column_number: 2, row_number: 2 }, flows: "down" },
};

export function factoryOf({ column }: MadeUpLine): Factory {
  return column ? COLUMN_FACTORIES[column] : MAIN_FACTORY;
}

function lineOf(madeUpLine: MadeUpLine): Line {
  const { key, steps, feeds, exitNames = [], storage, parkedItemCounts = [], column, shipsBy = column ? "train" : "rocket", group, byEmail } = madeUpLine;
  return {
    key,
    name: `Line ${key}`,
    factory_name: factoryOf(madeUpLine).name,
    steps: steps.map(({ places }, index) => ({ name: `Step ${index}`, label: `${key}::${index}`, places, expected_days: 2, requires: [] })),
    exits: exitNames.map((exitName, index) => ({ name: exitName, label: `${key}::exit-${index}` })),
    storage: storage ? { name: "Backlog", label: `${key}::backlog`, capacity: storage.capacity, priority_prefix: "priority::" } : null,
    category: null,
    only: byEmail ? { client: null, by_email: true, no_other_category: false } : null,
    ships_by: shipsBy,
    group: group ?? null,
    parked: parkedItemCounts.map((_, index) => ({ name: `Parked ${index}`, label: `${key}::parked-${index}` })),
    destination: feeds ? { kind: "feeds", line: feeds } : { kind: "ends_at", state: `${key} done` },
  };
}

/** What every made-up work item has, whatever holds it. */
function workItem(workItemId: number) {
  return {
    work_item_id: workItemId,
    iid: workItemId,
    project_path: "group/project",
    title: `Item ${workItemId}`,
    web_url: "https://gitlab.example/item",
    assignees: [],
    feature_ids: [],
    client_key: null,
  };
}

export function strayItems(firstWorkItemId: number, itemCount: number): StrayItem[] {
  return Array.from({ length: itemCount }, (_, index) => ({
    ...workItem(firstWorkItemId + index),
    labels: [],
    updated_at: "2026-11-03T09:00:00Z",
  }));
}

function floorItems(firstWorkItemId: number, itemCount: number, places: number): FloorItem[] {
  return Array.from({ length: itemCount }, (_, index) => ({
    ...workItem(firstWorkItemId + index),
    days_in_step: 1,
    expected_days: 2,
    age_tone: "within",
    work_item_deadline_status: "none",
    item_warnings: [],
    item_place: index < places ? "in_work" : "waiting",
    item_merge_requests: [],
  }));
}

function storedItems(firstWorkItemId: number, itemCount: number): StoredItem[] {
  return Array.from({ length: itemCount }, (_, index) => ({
    ...workItem(firstWorkItemId + index),
    priority: null,
    days_in_storage: index,
    item_warnings: [],
  }));
}

function madeUpLineFloor(madeUpLine: MadeUpLine, lineIndex: number): LineFloor {
  const { key, steps, parkedItemCounts = [], spilledItemCount = 0, storage, loadingCount } = madeUpLine;
  const line = lineOf(madeUpLine);
  // Every line numbers its work items in its own ten thousand, every part of it in its own hundred.
  const firstWorkItemId = (lineIndex + 1) * 10000;
  const stationFloors = steps.map(({ places, itemCount }, index): StationFloor => {
    const isBottleneck = itemCount >= 2 * places;
    return {
      step_label: `${key}::${index}`,
      station_state: isBottleneck ? "bottleneck" : "running",
      belt_state: isBottleneck ? "stopped" : "moving",
      floor_items: floorItems(firstWorkItemId + index * 100, itemCount, places),
      work_item_count_lacking_requirement: 0,
    };
  });
  let storageFloor: StorageFloor | null = null;
  if (storage) {
    storageFloor = {
      name: "Backlog",
      label: `${key}::backlog`,
      capacity: storage.capacity,
      work_item_count: storage.itemCount,
      overflowing: storage.capacity !== null && storage.itemCount > storage.capacity,
      stored_items: storedItems(firstWorkItemId + 1000, storage.itemCount),
    };
  }
  return {
    key,
    station_floors: stationFloors,
    exit_counts: line.exits.map((exit, index) => ({ label: exit.label, work_item_count: index + 3 })),
    released_work_item_count: line.destination.kind === "ends_at" ? 10 + lineIndex : 0,
    silo: {
      loading_rocket: loadingCount === undefined ? null : { title: "Sprint", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: loadingCount },
      loading_rocket_items: [],
      launched_rockets: [{ title: "", start_date: "2026-10-25", due_date: "2026-11-21", work_item_count: 5 }],
      closed_work_item_count: 20 + lineIndex,
    },
    spilled_items: strayItems(firstWorkItemId + 2000, spilledItemCount),
    parked_tank_floors: line.parked.map((parkedTank, index) => ({
      ...parkedTank,
      stray_items: strayItems(firstWorkItemId + 3000 + index * 100, parkedItemCounts[index]!),
    })),
    storage_floor: storageFloor,
  };
}

/** A configuration with a floor snapshot made from it. */
export interface FloorConfigurationWithSnapshot {
  floorConfiguration: FloorConfiguration;
  floorSnapshot: FloorSnapshot;
}

/** The floor of these lines, which stand in these factories. With ore patches, the ore lies in the main factory; without any, the floor shows no ore. */
export function madeUpFloor({ factories, madeUpLines, orePatches }: { factories: Factory[]; madeUpLines: MadeUpLine[]; orePatches: OrePatch[] }): FloorConfigurationWithSnapshot {
  return {
    floorConfiguration: {
      gitlab: { groups: [], projects: [] },
      feature_source: { kind: "epic" },
      factories,
      lines: madeUpLines.map(lineOf),
      checks: [],
      clients: [],
      ore_factory_name: orePatches.length > 0 ? MAIN_FACTORY.name : null,
    },
    floorSnapshot: {
      line_floors: madeUpLines.map(madeUpLineFloor),
      feature_progresses: [],
      released_work_item_count: 0,
      open_work_item_count: 0,
      parked_work_item_count: 0,
      off_floor_work_item_count: 0,
      ore_patches: orePatches,
    },
  };
}
