// Two factories of columns, one flowing down and one flowing up, whose columns have exits: one, two or three, with names of one line and of several,
// beside a column without exits that parks work items on its left, in a group (the last of its columns included) and outside any.
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import type { ColumnFlow } from "../ColumnFlow";
import { COLUMN_FACTORIES, type FloorConfigurationWithSnapshot, madeUpFloor, type MadeUpLine } from "./madeUpFloor";

/** The same columns in both factories, so that only the way they flow tells the two apart. */
function columnsFlowing(columnFlow: ColumnFlow): MadeUpLine[] {
  const keyOf = (name: string): string => `${name}-${columnFlow}`;
  return [
    {
      key: keyOf("claims"),
      steps: [
        { placeCount: 2, workItemCount: 4 },
        { placeCount: 1, workItemCount: 1 },
      ],
      exitNames: ["Refused", "Closed without development", "Handed over to another team before any work"],
      storage: { capacity: 10, workItemCount: 3 },
      spilledWorkItemCount: 1,
      column: columnFlow,
      group: "From clients",
      loadingCount: 3,
    },
    { key: keyOf("orders"), steps: [{ placeCount: 1, workItemCount: 2 }], parkedWorkItemCounts: [2], column: columnFlow, group: "From clients" },
    {
      key: keyOf("returns"),
      steps: [{ placeCount: 6, workItemCount: 7 }],
      exitNames: ["Closed without development", "Duplicate"],
      parkedWorkItemCounts: [1],
      column: columnFlow,
      group: "From clients",
    },
    { key: keyOf("repairs"), steps: [{ placeCount: 1, workItemCount: 0 }], exitNames: ["Not a defect"], column: columnFlow },
  ];
}

export function columnsWithExitsFloor(): FloorConfigurationWithSnapshot {
  return madeUpFloor({
    factories: [COLUMN_FACTORIES[FactoryFlow.Up], COLUMN_FACTORIES[FactoryFlow.Down]],
    madeUpLines: [...columnsFlowing(FactoryFlow.Down), ...columnsFlowing(FactoryFlow.Up)],
    orePatches: [],
  });
}
