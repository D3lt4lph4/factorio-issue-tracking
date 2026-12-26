// Builds a floor for the tests from lines described in a few words: its configuration, and the floor snapshot the back end would send for it,
// with one entry per line, station, exit and parked tank.
import type { Factory } from "../../../api/generated/Factory";
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorWorkItem } from "../../../api/generated/FloorWorkItem";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import type { Line } from "../../../api/generated/Line";
import type { LineFloor } from "../../../api/generated/LineFloor";
import type { OrePatch } from "../../../api/generated/OrePatch";
import type { StationFloor } from "../../../api/generated/StationFloor";
import type { StorageFloor } from "../../../api/generated/StorageFloor";
import type { StoredWorkItem } from "../../../api/generated/StoredWorkItem";
import type { StrayWorkItem } from "../../../api/generated/StrayWorkItem";
import { AgeTone } from "../../../api/servedList/AgeTone";
import { BeltState } from "../../../api/servedList/BeltState";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import { FeatureSourceKind } from "../../../api/servedList/FeatureSourceKind";
import { LineDestinationKind } from "../../../api/servedList/LineDestinationKind";
import { Shipping } from "../../../api/servedList/Shipping";
import { StationState } from "../../../api/servedList/StationState";
import { WorkItemDeadlineStatus } from "../../../api/servedList/WorkItemDeadlineStatus";
import { WorkItemPlace } from "../../../api/servedList/WorkItemPlace";
import type { ColumnFlow } from "../ColumnFlow";

/** A line of a made-up floor, with how many work items stand at each of its parts. */
export interface MadeUpLine {
  key: string;
  /** Per step: its places, and how many work items are at it. */
  steps: { places: number; workItemCount: number }[];
  /** The line it feeds; it ends when absent. */
  feeds?: string;
  /** By an exit of each of these names, 3 work items left the line, then 4, then 5... */
  exitNames?: string[];
  storage?: { capacity: number | null; workItemCount: number };
  /** How many work items each parked tank holds, in the order of the tanks. */
  parkedWorkItemCounts?: number[];
  spilledWorkItemCount?: number;
  /** Which factory of columns it stands in; it is a row of the main factory when absent. */
  column?: ColumnFlow;
  /** When absent, a column ships by train and a row by rocket. */
  shipsBy?: Shipping;
  group?: string;
  byEmail?: boolean;
  /** What the rocket or train being loaded carries; none is loading when absent. */
  loadingCount?: number;
}

export const MAIN_FACTORY: Factory = { name: "Main", zone: { column_number: 1, row_number: 1 }, flows: FactoryFlow.Right };
export const COLUMN_FACTORIES: Record<ColumnFlow, Factory> = {
  [FactoryFlow.Up]: { name: "From clients", zone: { column_number: 2, row_number: 1 }, flows: FactoryFlow.Up },
  [FactoryFlow.Down]: { name: "From us", zone: { column_number: 2, row_number: 2 }, flows: FactoryFlow.Down },
};

export function factoryOf({ column }: MadeUpLine): Factory {
  return column ? COLUMN_FACTORIES[column] : MAIN_FACTORY;
}

function lineOf(madeUpLine: MadeUpLine): Line {
  const { key, steps, feeds, exitNames = [], storage, parkedWorkItemCounts = [], column, shipsBy = column ? Shipping.Train : Shipping.Rocket, group, byEmail }: MadeUpLine = madeUpLine;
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
    parked: parkedWorkItemCounts.map((_, index) => ({ name: `Parked ${index}`, label: `${key}::parked-${index}` })),
    destination: feeds ? { kind: LineDestinationKind.Feeds, line: feeds } : { kind: LineDestinationKind.EndsAt, state: `${key} done` },
  };
}

/** What every made-up work item has, whatever holds it. */
type MadeUpWorkItem = Omit<StrayWorkItem, "labels" | "updated_at">;

function workItem(workItemId: number): MadeUpWorkItem {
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

export function strayWorkItems(firstWorkItemId: number, workItemCount: number): StrayWorkItem[] {
  return Array.from({ length: workItemCount }, (_, index) => ({
    ...workItem(firstWorkItemId + index),
    labels: [],
    updated_at: "2026-11-03T09:00:00Z",
  }));
}

function floorWorkItems(firstWorkItemId: number, workItemCount: number, places: number): FloorWorkItem[] {
  return Array.from({ length: workItemCount }, (_, index) => ({
    ...workItem(firstWorkItemId + index),
    days_in_step: 1,
    expected_days: 2,
    age_tone: AgeTone.Within,
    work_item_deadline_status: WorkItemDeadlineStatus.NoDeadline,
    work_item_warnings: [],
    work_item_place: index < places ? WorkItemPlace.InWork : WorkItemPlace.Waiting,
    work_item_merge_requests: [],
  }));
}

function storedWorkItems(firstWorkItemId: number, workItemCount: number): StoredWorkItem[] {
  return Array.from({ length: workItemCount }, (_, index) => ({
    ...workItem(firstWorkItemId + index),
    priority: null,
    days_in_storage: index,
    work_item_warnings: [],
  }));
}

function madeUpLineFloor(madeUpLine: MadeUpLine, lineIndex: number): LineFloor {
  const { key, steps, parkedWorkItemCounts = [], spilledWorkItemCount = 0, storage, loadingCount }: MadeUpLine = madeUpLine;
  const line: Line = lineOf(madeUpLine);
  // Every line numbers its work items in its own ten thousand, every part of it in its own hundred.
  const firstWorkItemId: number = (lineIndex + 1) * 10000;
  const stationFloors: StationFloor[] = steps.map(({ places, workItemCount }, index): StationFloor => {
    const isBottleneck: boolean = workItemCount >= 2 * places;
    return {
      step_label: `${key}::${index}`,
      station_state: isBottleneck ? StationState.Bottleneck : StationState.Running,
      belt_state: isBottleneck ? BeltState.Stopped : BeltState.Moving,
      floor_work_items: floorWorkItems(firstWorkItemId + index * 100, workItemCount, places),
      work_item_count_lacking_requirement: 0,
    };
  });
  let storageFloor: StorageFloor | null = null;
  if (storage) {
    storageFloor = {
      name: "Backlog",
      label: `${key}::backlog`,
      capacity: storage.capacity,
      work_item_count: storage.workItemCount,
      overflowing: storage.capacity !== null && storage.workItemCount > storage.capacity,
      stored_work_items: storedWorkItems(firstWorkItemId + 1000, storage.workItemCount),
    };
  }
  return {
    key,
    station_floors: stationFloors,
    exit_counts: line.exits.map((exit, index) => ({ label: exit.label, work_item_count: index + 3 })),
    released_work_item_count: line.destination.kind === LineDestinationKind.EndsAt ? 10 + lineIndex : 0,
    silo: {
      loading_rocket: loadingCount === undefined ? null : { title: "Sprint", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: loadingCount },
      loading_rocket_work_items: [],
      launched_rockets: [{ title: "", start_date: "2026-10-25", due_date: "2026-11-21", work_item_count: 5 }],
      closed_work_item_count: 20 + lineIndex,
    },
    spilled_work_items: strayWorkItems(firstWorkItemId + 2000, spilledWorkItemCount),
    parked_tank_floors: line.parked.map((parkedTank, index) => ({
      ...parkedTank,
      stray_work_items: strayWorkItems(firstWorkItemId + 3000 + index * 100, parkedWorkItemCounts[index]!),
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
      feature_source: { kind: FeatureSourceKind.Epic },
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
