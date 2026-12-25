// A made-up floor whose lines, taken together, have every part a floor can show and the sample lacks: three factories, columns flowing down and up,
// with and without a storage, groups, parked tanks, spilled items, ore patches, a line fed by four others, an overflowing storage and
// overflowing belts. Its floor snapshot is what the back end would send: one entry per line, station, exit and parked tank.
import type { Factory } from "../../../api/generated/Factory";
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorItem } from "../../../api/generated/FloorItem";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import type { Line } from "../../../api/generated/Line";
import type { LineFloor } from "../../../api/generated/LineFloor";
import type { StationFloor } from "../../../api/generated/StationFloor";
import type { StorageFloor } from "../../../api/generated/StorageFloor";
import type { StoredItem } from "../../../api/generated/StoredItem";
import type { StrayItem } from "../../../api/generated/StrayItem";

/** A line of the made-up floor, with how many work items stand at each of its parts. */
interface MadeUpLine {
  key: string;
  /** Per step: its places, and how many work items are at it. */
  steps: { places: number; itemCount: number }[];
  /** The line it feeds; it ends when absent. */
  feeds?: string;
  exitCount?: number;
  storage?: { capacity: number | null; itemCount: number };
  /** How many work items each parked tank holds, in the order of the tanks. */
  parkedItemCounts?: number[];
  spilledItemCount?: number;
  /** The way its column flows; the line ships by rocket when absent. */
  column?: "down" | "up";
  group?: string;
  byEmail?: boolean;
  /** What the rocket or train being loaded carries; none is loading when absent. */
  loadingCount?: number;
}

const MAIN_FACTORY: Factory = { name: "Main", zone: { column_number: 1, row_number: 1 } };
/** Named after what the floor shows today: the group of its first column, or "By train" when it has none. */
const COLUMN_FACTORIES: Record<"down" | "up", Factory> = {
  up: { name: "By train", zone: { column_number: 2, row_number: 1 } },
  down: { name: "From us", zone: { column_number: 2, row_number: 2 } },
};

const MADE_UP_LINES: MadeUpLine[] = [
  // The main factory: `design` is fed by one line, `development` by four, `support` stands alone.
  { key: "ideas", steps: [{ places: 1, itemCount: 0 }], feeds: "design", exitCount: 1 },
  {
    key: "design",
    steps: [
      { places: 2, itemCount: 5 },
      { places: 3, itemCount: 2 },
    ],
    feeds: "development",
    exitCount: 2,
    parkedItemCounts: [2, 1],
    spilledItemCount: 2,
    loadingCount: 1,
  },
  { key: "studies", steps: [{ places: 5, itemCount: 9 }], feeds: "development", spilledItemCount: 1 },
  { key: "bugs", steps: [{ places: 1, itemCount: 4 }], feeds: "development", storage: { capacity: 10, itemCount: 3 } },
  { key: "audits", steps: [{ places: 2, itemCount: 1 }], feeds: "development", exitCount: 1, parkedItemCounts: [1], byEmail: true },
  {
    key: "development",
    steps: [
      { places: 4, itemCount: 40 },
      { places: 2, itemCount: 3 },
      { places: 7, itemCount: 11 },
    ],
    storage: { capacity: 4, itemCount: 6 },
    parkedItemCounts: [1, 3],
    spilledItemCount: 3,
    loadingCount: 6,
  },
  {
    key: "support",
    steps: [{ places: 1, itemCount: 2 }],
    storage: { capacity: null, itemCount: 0 },
    parkedItemCounts: [1, 0, 2, 1],
    spilledItemCount: 1,
    byEmail: true,
  },
  // The columns flowing down.
  {
    key: "contracts",
    steps: [
      { places: 2, itemCount: 7 },
      { places: 6, itemCount: 6 },
    ],
    storage: { capacity: 2, itemCount: 5 },
    parkedItemCounts: [2, 1],
    spilledItemCount: 1,
    column: "down",
    group: "From us",
    loadingCount: 3,
  },
  { key: "renewals", steps: [{ places: 1, itemCount: 2 }], parkedItemCounts: [1, 1], spilledItemCount: 2, column: "down", group: "From us" },
  { key: "surveys", steps: [{ places: 3, itemCount: 30 }], parkedItemCounts: [0, 4], column: "down" },
  { key: "invoices", steps: [{ places: 12, itemCount: 13 }], storage: { capacity: null, itemCount: 1 }, column: "down", group: "Accounts" },
  // The columns flowing up.
  { key: "questions", steps: [{ places: 1, itemCount: 1 }], column: "up" },
  {
    key: "mail",
    steps: [
      { places: 2, itemCount: 8 },
      { places: 1, itemCount: 30 },
      { places: 4, itemCount: 0 },
    ],
    storage: { capacity: 3, itemCount: 4 },
    parkedItemCounts: [1, 1, 2],
    spilledItemCount: 1,
    column: "up",
    group: "By e-mail",
    byEmail: true,
    loadingCount: 2,
  },
  { key: "calls", steps: [{ places: 2, itemCount: 5 }], parkedItemCounts: [1, 2], spilledItemCount: 1, column: "up", group: "By e-mail" },
  { key: "visits", steps: [{ places: 1, itemCount: 0 }], storage: { capacity: null, itemCount: 0 }, parkedItemCounts: [3], column: "up", group: "By e-mail" },
];

function lineOf(madeUpLine: MadeUpLine): Line {
  const { key, steps, feeds, exitCount = 0, storage, parkedItemCounts = [], column, group, byEmail } = madeUpLine;
  return {
    key,
    name: `Line ${key}`,
    factory_name: (column ? COLUMN_FACTORIES[column] : MAIN_FACTORY).name,
    steps: steps.map(({ places }, index) => ({ name: `Step ${index}`, label: `${key}::${index}`, places, expected_days: 2, requires: [] })),
    exits: Array.from({ length: exitCount }, (_, index) => ({ name: `Exit ${index}`, label: `${key}::exit-${index}` })),
    storage: storage ? { name: "Backlog", label: `${key}::backlog`, capacity: storage.capacity, priority_prefix: "priority::" } : null,
    category: null,
    only: byEmail ? { client: null, by_email: true, no_other_category: false } : null,
    ships_by: column ? "train" : "rocket",
    group: group ?? null,
    flows: column ?? "down",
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

function strayItems(firstWorkItemId: number, itemCount: number): StrayItem[] {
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
    item_schedule: "none",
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

/**
 * The made-up floor with only the lines the arguments keep, and with or without its ore. With the ore but without the lines of the main
 * factory, that factory holds the ore alone: the back end refuses such a configuration today, the layout still draws it.
 */
export function everyPartFloor(kept: { mainLines: boolean; columnsDown: boolean; columnsUp: boolean; ore: boolean }): FloorConfigurationWithSnapshot {
  const keptLines = MADE_UP_LINES.filter(({ column }) => {
    if (column === "down") {
      return kept.columnsDown;
    }
    if (column === "up") {
      return kept.columnsUp;
    }
    return kept.mainLines;
  });
  const factories: Factory[] = [];
  if (kept.mainLines || kept.ore) {
    factories.push(MAIN_FACTORY);
  }
  if (kept.columnsUp) {
    factories.push(COLUMN_FACTORIES.up);
  }
  if (kept.columnsDown) {
    factories.push(COLUMN_FACTORIES.down);
  }
  const orePatches = [
    { name: "mobile", work_item_count: 5000, stray_items: strayItems(1, 2) },
    { name: "support", work_item_count: 120, stray_items: [] },
    { name: "web", work_item_count: 14, stray_items: [] },
    { name: "docs", work_item_count: 1, stray_items: strayItems(3, 1) },
  ];
  return {
    floorConfiguration: {
      gitlab: { groups: [], projects: [] },
      feature_source: { kind: "epic" },
      factories,
      lines: keptLines.map(lineOf),
      checks: [],
      clients: [],
      ore: kept.ore,
      ore_factory_name: kept.ore ? MAIN_FACTORY.name : null,
    },
    floorSnapshot: {
      line_floors: keptLines.map(madeUpLineFloor),
      feature_progresses: [],
      released_work_item_count: 0,
      open_work_item_count: 0,
      parked_work_item_count: 0,
      off_floor_work_item_count: 0,
      ore_patches: kept.ore ? orePatches : [],
    },
  };
}
