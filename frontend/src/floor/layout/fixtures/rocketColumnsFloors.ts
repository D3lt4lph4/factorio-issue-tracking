// Floors with columns shipping by rocket: one alone, some beside columns shipping by train, and a whole factory of them linked to others by tracks.
import { COLUMN_FACTORIES, type FloorConfigurationWithSnapshot, madeUpFloor, type MadeUpLine, MAIN_FACTORY } from "./madeUpFloor";

function urgentColumn(columnFlow: "down" | "up"): MadeUpLine {
  return {
    key: `urgent-${columnFlow}`,
    steps: [
      { places: 2, workItemCount: 5 },
      { places: 1, workItemCount: 1 },
    ],
    exitNames: ["Closed without development"],
    storage: { capacity: 10, workItemCount: 2 },
    parkedWorkItemCounts: [1],
    spilledWorkItemCount: 1,
    column: columnFlow,
    shipsBy: "rocket",
    loadingCount: 4,
  };
}

/** One factory holding one column. */
export function rocketColumnAloneFloor(columnFlow: "down" | "up"): FloorConfigurationWithSnapshot {
  return madeUpFloor({ factories: [COLUMN_FACTORIES[columnFlow]], madeUpLines: [urgentColumn(columnFlow)], orePatches: [] });
}

/** In a group a rocket between two trains, then two rockets as close as columns stand; outside it a last rocket. */
function rocketAndTrainColumnsFlowing(columnFlow: "down" | "up"): MadeUpLine[] {
  const keyOf = (name: string): string => `${name}-${columnFlow}`;
  return [
    { key: keyOf("support"), steps: [{ places: 2, workItemCount: 3 }], column: columnFlow, group: "From clients", loadingCount: 6 },
    { ...urgentColumn(columnFlow), group: "From clients" },
    { key: keyOf("returns"), steps: [{ places: 6, workItemCount: 7 }], exitNames: ["Duplicate"], parkedWorkItemCounts: [2], column: columnFlow, group: "From clients", loadingCount: 2 },
    { key: keyOf("security"), steps: [{ places: 1, workItemCount: 0 }], column: columnFlow, shipsBy: "rocket", group: "From clients" },
    { key: keyOf("refunds"), steps: [{ places: 1, workItemCount: 1 }], column: columnFlow, shipsBy: "rocket", group: "From clients", loadingCount: 5 },
    { key: keyOf("audits"), steps: [{ places: 1, workItemCount: 2 }], column: columnFlow, shipsBy: "rocket", loadingCount: 1 },
  ];
}

/** The same columns in two linked factories, one flowing down and one flowing up. */
export function rocketAndTrainColumnsFloor(): FloorConfigurationWithSnapshot {
  return madeUpFloor({
    factories: [COLUMN_FACTORIES.up, COLUMN_FACTORIES.down],
    madeUpLines: [...rocketAndTrainColumnsFlowing("down"), ...rocketAndTrainColumnsFlowing("up")],
    orePatches: [],
  });
}

/** A factory of columns that all ship by rocket, between a factory of rows and one with a platform: a track to each. */
export function rocketColumnsLinkedFloor(): FloorConfigurationWithSnapshot {
  return madeUpFloor({
    factories: [MAIN_FACTORY, COLUMN_FACTORIES.up, COLUMN_FACTORIES.down],
    madeUpLines: [
      { key: "development", steps: [{ places: 2, workItemCount: 3 }] },
      urgentColumn("up"),
      { key: "security-up", steps: [{ places: 1, workItemCount: 2 }], column: "up", shipsBy: "rocket" },
      { key: "support-down", steps: [{ places: 2, workItemCount: 3 }], column: "down", loadingCount: 6 },
    ],
    orePatches: [],
  });
}
