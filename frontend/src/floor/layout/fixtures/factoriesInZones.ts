// Floors made only to place factories and link them by tracks: each factory stands in a given zone and holds lines of one step, with nothing on them.
import type { FactoryFlow } from "../../../api/generated/FactoryFlow";
import type { Line } from "../../../api/generated/Line";
import type { Zone } from "../../../api/generated/Zone";
import type { FloorConfigurationWithSnapshot } from "./madeUpFloor";

/** How the lines of a factory are drawn. */
export type LinesDrawnAs = "rows" | "columnsDown" | "columnsUp";

const FACTORY_FLOWS: Record<LinesDrawnAs, FactoryFlow> = { rows: "right", columnsDown: "down", columnsUp: "up" };

export interface MadeUpFactory {
  /** As in the configuration: letters for the column, then the number of the row. It is the name of the factory too. */
  zoneName: string;
  linesDrawnAs: LinesDrawnAs;
  lineCount?: number;
}

/** The factories in the order given, which need not be that of their zones. */
export function factoriesInZones(madeUpFactories: MadeUpFactory[]): FloorConfigurationWithSnapshot {
  const lines: Line[] = madeUpFactories.flatMap(({ zoneName, linesDrawnAs, lineCount = 1 }) => Array.from({ length: lineCount }, (_, lineIndex) => lineOfFactory(zoneName, linesDrawnAs, lineIndex)));
  return {
    floorConfiguration: {
      gitlab: { groups: [], projects: [] },
      feature_source: { kind: "epic" },
      factories: madeUpFactories.map(({ zoneName, linesDrawnAs }) => ({ name: zoneName, zone: zoneNamed(zoneName), flows: FACTORY_FLOWS[linesDrawnAs] })),
      lines,
      checks: [],
      clients: [],
      ore_factory_name: null,
    },
    floorSnapshot: {
      line_floors: lines.map((line) => ({
        key: line.key,
        station_floors: line.steps.map((step) => ({ step_label: step.label, station_state: "idle", belt_state: "moving", floor_work_items: [], work_item_count_lacking_requirement: 0 })),
        exit_counts: [],
        released_work_item_count: 0,
        silo: { loading_rocket: null, loading_rocket_work_items: [], launched_rockets: [], closed_work_item_count: 0 },
        spilled_work_items: [],
        parked_tank_floors: [],
        storage_floor: null,
      })),
      feature_progresses: [],
      released_work_item_count: 0,
      open_work_item_count: 0,
      parked_work_item_count: 0,
      off_floor_work_item_count: 0,
      ore_patches: [],
    },
  };
}

/** The zone of a name such as `B2`; its column has one letter: no test needs more than 26 columns. */
export function zoneNamed(zoneName: string): Zone {
  return { column_number: zoneName.charCodeAt(0) - "A".charCodeAt(0) + 1, row_number: Number(zoneName.slice(1)) };
}

function lineOfFactory(factoryName: string, linesDrawnAs: LinesDrawnAs, lineIndex: number): Line {
  const key: string = `${factoryName}-line-${lineIndex}`;
  return {
    key,
    name: `Line ${lineIndex} of ${factoryName}`,
    factory_name: factoryName,
    steps: [{ name: "Doing", label: `${key}::doing`, places: 2, expected_days: 2, requires: [] }],
    exits: [],
    storage: null,
    category: null,
    only: null,
    ships_by: linesDrawnAs === "rows" ? "rocket" : "train",
    group: null,
    parked: [],
    destination: { kind: "ends_at", state: "done" },
  };
}
