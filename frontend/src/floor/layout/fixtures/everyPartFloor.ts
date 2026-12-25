// A made-up floor whose lines, taken together, have every part a floor can show and the sample lacks: three factories, columns flowing down and up,
// with and without a storage, groups, parked tanks, spilled items, ore patches, a line fed by four others, an overflowing storage and
// overflowing belts. Its columns have no exits.
import type { Factory } from "../../../api/generated/Factory";
import type { OrePatch } from "../../../api/generated/OrePatch";
import { COLUMN_FACTORIES, factoryOf, type FloorConfigurationWithSnapshot, madeUpFloor, type MadeUpLine, MAIN_FACTORY, strayItems } from "./madeUpFloor";

const MADE_UP_LINES: MadeUpLine[] = [
  // The main factory: `design` is fed by one line, `development` by four, `support` stands alone.
  { key: "ideas", steps: [{ places: 1, itemCount: 0 }], feeds: "design", exitNames: ["Exit 0"] },
  {
    key: "design",
    steps: [
      { places: 2, itemCount: 5 },
      { places: 3, itemCount: 2 },
    ],
    feeds: "development",
    exitNames: ["Exit 0", "Exit 1"],
    parkedItemCounts: [2, 1],
    spilledItemCount: 2,
    loadingCount: 1,
  },
  { key: "studies", steps: [{ places: 5, itemCount: 9 }], feeds: "development", spilledItemCount: 1 },
  { key: "bugs", steps: [{ places: 1, itemCount: 4 }], feeds: "development", storage: { capacity: 10, itemCount: 3 } },
  { key: "audits", steps: [{ places: 2, itemCount: 1 }], feeds: "development", exitNames: ["Exit 0"], parkedItemCounts: [1], byEmail: true },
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

/** The made-up floor with only the factories the arguments keep. The ore lies in the main factory. */
export function everyPartFloor(kept: { mainFactory: "withOre" | "withoutOre" | "absent"; columnsDown: boolean; columnsUp: boolean }): FloorConfigurationWithSnapshot {
  const factories: Factory[] = [];
  if (kept.mainFactory !== "absent") {
    factories.push(MAIN_FACTORY);
  }
  if (kept.columnsUp) {
    factories.push(COLUMN_FACTORIES.up);
  }
  if (kept.columnsDown) {
    factories.push(COLUMN_FACTORIES.down);
  }
  const keptLines = MADE_UP_LINES.filter((madeUpLine) => factories.includes(factoryOf(madeUpLine)));
  const orePatches: OrePatch[] = [
    { name: "mobile", work_item_count: 5000, stray_items: strayItems(1, 2) },
    { name: "support", work_item_count: 120, stray_items: [] },
    { name: "web", work_item_count: 14, stray_items: [] },
    { name: "docs", work_item_count: 1, stray_items: strayItems(3, 1) },
  ];
  return madeUpFloor({ factories, madeUpLines: keptLines, orePatches: kept.mainFactory === "withOre" ? orePatches : [] });
}
