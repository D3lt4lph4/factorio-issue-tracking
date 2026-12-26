// Floors made only to place factories and link them by tracks: each factory stands in a given zone and holds lines of one step, with nothing on them.
import type { Line } from "../../../api/generated/Line";
import type { Zone } from "../../../api/generated/Zone";
import { BeltState } from "../../../api/servedList/BeltState";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import { FeatureSourceKind } from "../../../api/servedList/FeatureSourceKind";
import { LineDestinationKind } from "../../../api/servedList/LineDestinationKind";
import { Shipping } from "../../../api/servedList/Shipping";
import { StationState } from "../../../api/servedList/StationState";
import { LinesDrawnAs } from "./LinesDrawnAs";
import type { FloorConfigurationWithSnapshot } from "./madeUpFloor";
import type { Step } from "../../../api/generated/Step";
import type { Factory } from "../../../api/generated/Factory";
import type { LineFloor } from "../../../api/generated/LineFloor";
import type { StationFloor } from "../../../api/generated/StationFloor";

const FACTORY_FLOWS: Record<LinesDrawnAs, FactoryFlow> = { [LinesDrawnAs.Rows]: FactoryFlow.Right, [LinesDrawnAs.ColumnsDown]: FactoryFlow.Down, [LinesDrawnAs.ColumnsUp]: FactoryFlow.Up };

export interface MadeUpFactory {
  /** As in the configuration: letters for the column, then the number of the row. It is the name of the factory too. */
  zoneName: string;
  linesDrawnAs: LinesDrawnAs;
  lineCount?: number;
}

/** The factories in the order given, which need not be that of their zones. */
export function factoriesInZones(madeUpFactories: MadeUpFactory[]): FloorConfigurationWithSnapshot {
  const lines: Line[] = madeUpFactories.flatMap(({ zoneName, linesDrawnAs, lineCount = 1 }: MadeUpFactory): Line[] => Array.from({ length: lineCount }, (_: undefined, lineIndex: number): Line => lineOfFactory(zoneName, linesDrawnAs, lineIndex)));
  return {
    floorConfiguration: {
      gitlab: { groups: [], projects: [] },
      feature_source: { kind: FeatureSourceKind.Epic },
      factories: madeUpFactories.map(({ zoneName, linesDrawnAs }: MadeUpFactory): Factory => ({ name: zoneName, zone: zoneNamed(zoneName), flows: FACTORY_FLOWS[linesDrawnAs] })),
      lines,
      main_label_priority: [],
      checks: [],
      clients: [],
      ore_factory_name: null,
    },
    floorSnapshot: {
      line_floors: lines.map((line: Line): LineFloor => ({
        key: line.key,
        station_floors: line.steps.map((step: Step): StationFloor => ({ step_label: step.label, station_state: StationState.Idle, belt_state: BeltState.Moving, floor_work_items: [], work_item_count_lacking_requirement: 0 })),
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
    steps: [{ name: "Doing", label: `${key}::doing`, place_count: 2, expected_days: 2, requires: [] }],
    exits: [],
    storage: null,
    main_label: `cat::${key}`,
    only: null,
    ships_by: linesDrawnAs === LinesDrawnAs.Rows ? Shipping.Rocket : Shipping.Train,
    group: null,
    parked_tanks: [],
    destination: { kind: LineDestinationKind.EndsAt, final_state: "done" },
  };
}
