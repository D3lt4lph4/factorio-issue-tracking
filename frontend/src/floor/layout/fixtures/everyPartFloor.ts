// A made-up floor whose lines, taken together, have every part a floor can show and the sample lacks: three factories, columns flowing down and up,
// with and without a storage, groups, parked tanks, spilled items, ore patches, a line fed by four others, an overflowing storage and
// overflowing belts. Its columns have no exits.
import type { Factory } from "../../../api/generated/Factory";
import type { OrePatch } from "../../../api/generated/OrePatch";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import { KeptMainFactory } from "./KeptMainFactory";
import { COLUMN_FACTORIES, factoryOf, type FloorConfigurationWithSnapshot, madeUpFloor, type MadeUpLine, MAIN_FACTORY, oreWorkItems } from "./madeUpFloor";

const MADE_UP_LINES: MadeUpLine[] = [
  // The main factory: `design` is fed by one line, `development` by four, `support` stands alone.
  { key: "ideas", steps: [{ placeCount: 1, workItemCount: 0 }], fedLineKey: "design", exitNames: ["Exit 0"] },
  {
    key: "design",
    steps: [
      { placeCount: 2, workItemCount: 5 },
      { placeCount: 3, workItemCount: 2 },
    ],
    fedLineKey: "development",
    exitNames: ["Exit 0", "Exit 1"],
    parkedWorkItemCounts: [2, 1],
    spilledWorkItemCount: 2,
    loadingCount: 1,
  },
  { key: "studies", steps: [{ placeCount: 5, workItemCount: 9 }], fedLineKey: "development", spilledWorkItemCount: 1 },
  { key: "bugs", steps: [{ placeCount: 1, workItemCount: 4 }], fedLineKey: "development", storage: { capacity: 10, workItemCount: 3 } },
  { key: "audits", steps: [{ placeCount: 2, workItemCount: 1 }], fedLineKey: "development", exitNames: ["Exit 0"], parkedWorkItemCounts: [1], byEmail: true },
  {
    key: "development",
    steps: [
      { placeCount: 4, workItemCount: 40 },
      { placeCount: 2, workItemCount: 3 },
      { placeCount: 7, workItemCount: 11 },
    ],
    storage: { capacity: 4, workItemCount: 6 },
    parkedWorkItemCounts: [1, 3],
    spilledWorkItemCount: 3,
    loadingCount: 6,
  },
  {
    key: "support",
    steps: [{ placeCount: 1, workItemCount: 2 }],
    storage: { capacity: null, workItemCount: 0 },
    parkedWorkItemCounts: [1, 0, 2, 1],
    spilledWorkItemCount: 1,
    byEmail: true,
  },
  // The columns flowing down.
  {
    key: "contracts",
    steps: [
      { placeCount: 2, workItemCount: 7 },
      { placeCount: 6, workItemCount: 6 },
    ],
    storage: { capacity: 2, workItemCount: 5 },
    parkedWorkItemCounts: [2, 1],
    spilledWorkItemCount: 1,
    column: FactoryFlow.Down,
    group: "From us",
    loadingCount: 3,
  },
  { key: "renewals", steps: [{ placeCount: 1, workItemCount: 2 }], parkedWorkItemCounts: [1, 1], spilledWorkItemCount: 2, column: FactoryFlow.Down, group: "From us" },
  { key: "surveys", steps: [{ placeCount: 3, workItemCount: 30 }], parkedWorkItemCounts: [0, 4], column: FactoryFlow.Down },
  { key: "invoices", steps: [{ placeCount: 12, workItemCount: 13 }], storage: { capacity: null, workItemCount: 1 }, column: FactoryFlow.Down, group: "Accounts" },
  // The columns flowing up.
  { key: "questions", steps: [{ placeCount: 1, workItemCount: 1 }], column: FactoryFlow.Up },
  {
    key: "mail",
    steps: [
      { placeCount: 2, workItemCount: 8 },
      { placeCount: 1, workItemCount: 30 },
      { placeCount: 4, workItemCount: 0 },
    ],
    storage: { capacity: 3, workItemCount: 4 },
    parkedWorkItemCounts: [1, 1, 2],
    spilledWorkItemCount: 1,
    column: FactoryFlow.Up,
    group: "By e-mail",
    byEmail: true,
    loadingCount: 2,
  },
  { key: "calls", steps: [{ placeCount: 2, workItemCount: 5 }], parkedWorkItemCounts: [1, 2], spilledWorkItemCount: 1, column: FactoryFlow.Up, group: "By e-mail" },
  { key: "visits", steps: [{ placeCount: 1, workItemCount: 0 }], storage: { capacity: null, workItemCount: 0 }, parkedWorkItemCounts: [3], column: FactoryFlow.Up, group: "By e-mail" },
];

/** The made-up floor with only the factories the arguments keep. The ore lies in the main factory. */
export function everyPartFloor(kept: { mainFactory: KeptMainFactory; columnsDown: boolean; columnsUp: boolean }): FloorConfigurationWithSnapshot {
  const factories: Factory[] = [];
  if (kept.mainFactory !== KeptMainFactory.Absent) {
    factories.push(MAIN_FACTORY);
  }
  if (kept.columnsUp) {
    factories.push(COLUMN_FACTORIES[FactoryFlow.Up]);
  }
  if (kept.columnsDown) {
    factories.push(COLUMN_FACTORIES[FactoryFlow.Down]);
  }
  const keptLines: MadeUpLine[] = MADE_UP_LINES.filter((madeUpLine: MadeUpLine): boolean => factories.includes(factoryOf(madeUpLine)));
  const orePatches: OrePatch[] = [
    { name: "mobile", work_item_count: 5000, ore_work_items: oreWorkItems(1, 2) },
    { name: "support", work_item_count: 120, ore_work_items: [] },
    { name: "web", work_item_count: 14, ore_work_items: [] },
    { name: "docs", work_item_count: 1, ore_work_items: oreWorkItems(3, 1) },
  ];
  return madeUpFloor({ factories, madeUpLines: keptLines, orePatches: kept.mainFactory === KeptMainFactory.WithOre ? orePatches : [] });
}
