// Two factories of columns, one flowing down and one flowing up, whose columns have exits: one, two or three, with names of one line and of several,
// beside a column without exits that parks work items on its left, in a group (the last of its columns included) and outside any.
import { COLUMN_FACTORIES, type FloorConfigurationWithSnapshot, madeUpFloor, type MadeUpLine } from "./madeUpFloor";

/** The same columns in both factories, so that only the way they flow tells the two apart. */
function columnsFlowing(columnFlow: "down" | "up"): MadeUpLine[] {
  const keyOf = (name: string) => `${name}-${columnFlow}`;
  return [
    {
      key: keyOf("claims"),
      steps: [
        { places: 2, itemCount: 4 },
        { places: 1, itemCount: 1 },
      ],
      exitNames: ["Refused", "Closed without development", "Handed over to another team before any work"],
      storage: { capacity: 10, itemCount: 3 },
      spilledItemCount: 1,
      column: columnFlow,
      group: "From clients",
      loadingCount: 3,
    },
    { key: keyOf("orders"), steps: [{ places: 1, itemCount: 2 }], parkedItemCounts: [2], column: columnFlow, group: "From clients" },
    {
      key: keyOf("returns"),
      steps: [{ places: 6, itemCount: 7 }],
      exitNames: ["Closed without development", "Duplicate"],
      parkedItemCounts: [1],
      column: columnFlow,
      group: "From clients",
    },
    { key: keyOf("repairs"), steps: [{ places: 1, itemCount: 0 }], exitNames: ["Not a defect"], column: columnFlow },
  ];
}

export function columnsWithExitsFloor(): FloorConfigurationWithSnapshot {
  return madeUpFloor({
    factories: [COLUMN_FACTORIES.up, COLUMN_FACTORIES.down],
    madeUpLines: [...columnsFlowing("down"), ...columnsFlowing("up")],
    orePatches: [],
  });
}
