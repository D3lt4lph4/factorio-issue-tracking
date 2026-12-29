// The sample floor with one or more of every thing that can be selected.
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { Line } from "../../api/generated/Line";
import type { LineFloor } from "../../api/generated/LineFloor";
import type { StrayWorkItem } from "../../api/generated/StrayWorkItem";
import type { NoLineReason } from "../../api/generated/NoLineReason";
import type { OreWorkItem } from "../../api/generated/OreWorkItem";
import { NoLineReasonKind } from "../../api/servedList/NoLineReasonKind";
import { BeltState } from "../../api/servedList/BeltState";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { Shipping } from "../../api/servedList/Shipping";
import { StationState } from "../../api/servedList/StationState";
import { WorkItemWarningKind } from "../../api/servedList/WorkItemWarningKind";
import sampleFloorConfiguration from "../../floor/layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../../floor/layout/fixtures/sampleFloor.json";
import { madeUpStrayWorkItem } from "../../stray/fixtures/strayWorkItem";

export const DEVELOPMENT_LINE_INDEX: number = 3;

function strayWorkItem(id: number, { projectPath, assignees = [], labels = [] }: { projectPath: string; assignees?: string[]; labels?: string[] }): StrayWorkItem {
  return madeUpStrayWorkItem(id, { project_path: projectPath, title: `Stray ${id}`, web_url: `https://gitlab.example/${id}`, assignees, labels });
}

function oreWorkItem(id: number, { noLineReason = { kind: NoLineReasonKind.NoMainLabel }, ...strayWorkItemParts }: { projectPath: string; assignees?: string[]; labels?: string[]; noLineReason?: NoLineReason }): OreWorkItem {
  return { ...strayWorkItem(id, strayWorkItemParts), no_line_reason: noLineReason };
}

/** The sample configuration with two clients, a parked tank on the development line, the ore, and a support line that ships by train from a factory of its own. */
export function floorConfigurationWithEveryKindOfPlace(): FloorConfiguration {
  const floorConfiguration: FloorConfiguration = structuredClone(sampleFloorConfiguration) as FloorConfiguration;
  const developmentLine: Line = floorConfiguration.lines[DEVELOPMENT_LINE_INDEX]!;
  developmentLine.parked_tanks = [{ name: "Stale", label: "dev::stale" }];
  developmentLine.main_label = "cat::dev";
  floorConfiguration.factories.push({ name: "By train", zone: { column_number: 2, row_number: 1 }, flows: FactoryFlow.Down });
  floorConfiguration.lines.push({
    ...structuredClone(developmentLine),
    key: "support",
    name: "Support",
    factory_name: "By train",
    steps: [{ name: "Answer", label: "support::answer", place_count: 1, expected_days: 1, requires: [] }],
    storage: null,
    parked_tanks: [],
    ships_by: Shipping.Train,
  });
  floorConfiguration.ore_factory_name = "Main";
  floorConfiguration.clients = [
    { key: "north", name: "North", label: "North", projects: [] },
    { key: "south", name: "South", label: "South", projects: [] },
  ];
  return floorConfiguration;
}

/** The sample floor, at most three work items a place, with spilled and parked items, ore, a loading rocket and a loading train. */
export function floorWithEveryKindOfPlace(): FloorSnapshot {
  const floorSnapshot: FloorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
  for (const lineFloor of floorSnapshot.line_floors) {
    for (const stationFloor of lineFloor.station_floors) {
      stationFloor.floor_work_items = stationFloor.floor_work_items.slice(0, 3);
    }
  }
  const developmentLineFloor: LineFloor = floorSnapshot.line_floors[DEVELOPMENT_LINE_INDEX]!;
  developmentLineFloor.storage_floor!.stored_work_items = developmentLineFloor.storage_floor!.stored_work_items.slice(0, 3);
  developmentLineFloor.station_floors[0]!.floor_work_items[0]!.client_key = "north";
  developmentLineFloor.station_floors[0]!.floor_work_items[0]!.feature_ids = [];
  developmentLineFloor.station_floors[1]!.floor_work_items[0]!.work_item_warnings = [{ kind: WorkItemWarningKind.NoReviewer, repository: "group/api" }];
  developmentLineFloor.station_floors[1]!.floor_work_items[0]!.feature_ids = ["sample-billing", "99"];
  developmentLineFloor.station_floors[1]!.floor_work_items[0]!.work_item_merge_requests = [
    { repository: "api", web_url: "https://gitlab.example/mr/1", reviewers: [] },
    { repository: "web", web_url: "https://gitlab.example/mr/2", reviewers: ["user-a", "user-b"] },
  ];
  developmentLineFloor.station_floors[1]!.floor_work_items[1]!.assignees = [];
  developmentLineFloor.spilled_work_items = [strayWorkItem(901, { projectPath: "acme/app", assignees: ["user-a"], labels: ["cat::dev"] }), strayWorkItem(902, { projectPath: "acme/web" })];
  developmentLineFloor.parked_tank_floors = [{ name: "Stale", label: "dev::stale", stray_work_items: [strayWorkItem(903, { projectPath: "acme/app", assignees: ["user-spare"], labels: ["dev::stale"] })] }];
  developmentLineFloor.silo = {
    loading_rocket: { title: "", start_date: "2026-12-07", due_date: "2026-12-18", work_item_count: 1 },
    loading_rocket_work_items: [
      { work_item_id: 950, iid: 950, project_path: "acme/app", title: "Closed", web_url: "https://gitlab.example/950", assignees: ["user-a"], closed_at: "2026-12-10T09:00:00Z" },
    ],
    launched_rockets: [{ title: "", start_date: "2026-11-22", due_date: "2026-12-06", work_item_count: 4 }],
    closed_work_item_count: 5,
  };
  floorSnapshot.line_floors.push({
    ...structuredClone(developmentLineFloor),
    key: "support",
    station_floors: [{ step_label: "support::answer", station_state: StationState.Idle, belt_state: BeltState.Moving, floor_work_items: [], work_item_count_lacking_requirement: 0 }],
    storage_floor: null,
    spilled_work_items: [],
    parked_tank_floors: [],
  });
  floorSnapshot.ore_patches = [
    {
      name: "mobile",
      work_item_count: 3,
      ore_work_items: [
        oreWorkItem(910, { projectPath: "acme/mobile/web" }),
        oreWorkItem(911, { projectPath: "acme/mobile/app", assignees: ["user-a"], labels: ["bug", "cat::dev"], noLineReason: { kind: NoLineReasonKind.MainLabelsWithoutPriority, main_labels: ["bug", "cat::dev"] } }),
        oreWorkItem(912, { projectPath: "acme/mobile/app", labels: ["cat::dev"], noLineReason: { kind: NoLineReasonKind.NotTakenByLinesOfMainLabel, main_label: "cat::dev" } }),
      ],
    },
  ];
  floorSnapshot.feature_progresses.push(
    { feature_id: "4", title: "Empty", web_url: "https://gitlab.example/epics/4", released_work_item_count: 0, open_work_item_count: 0, not_started_work_item_count: 0, stuck_at: null },
    { feature_id: "5", title: "Planned", web_url: null, released_work_item_count: 0, open_work_item_count: 2, not_started_work_item_count: 2, stuck_at: null },
    { feature_id: "6", title: "Unknown step", web_url: null, released_work_item_count: 1, open_work_item_count: 1, not_started_work_item_count: 0, stuck_at: { line_key: "gone", step_label: "gone::step" } },
  );
  floorSnapshot.open_work_item_count = 30;
  floorSnapshot.parked_work_item_count = 1;
  floorSnapshot.off_floor_work_item_count = 5;
  return floorSnapshot;
}
