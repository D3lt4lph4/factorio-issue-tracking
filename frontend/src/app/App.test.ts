// The page rendered to HTML without a browser and compared with recorded HTML: texts, structure and classes, not colours, sizes or taps.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { Line } from "../api/generated/Line";
import type { LineFloor } from "../api/generated/LineFloor";
import type { StationFloor } from "../api/generated/StationFloor";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import type { NoLineReason } from "../api/generated/NoLineReason";
import type { OreWorkItem } from "../api/generated/OreWorkItem";
import { NoLineReasonKind } from "../api/servedList/NoLineReasonKind";
import { BeltState } from "../api/servedList/BeltState";
import { FactoryFlow } from "../api/servedList/FactoryFlow";
import { Shipping } from "../api/servedList/Shipping";
import { StationState } from "../api/servedList/StationState";
import { WorkItemWarningKind } from "../api/servedList/WorkItemWarningKind";
import { selectedClient } from "../client/selectedClient";
import { selectedFeature } from "../feature/selectedFeature";
import { ClientChoiceKind } from "../floor/ClientChoiceKind";
import sampleFloorConfiguration from "../floor/layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { FloorHitKind } from "../floor/layout/FloorHitKind";
import { layoutFloor } from "../floor/layout/floorLayout";
import { loadedFloorConfiguration, loadedFloorLayout, loadedFloorSnapshot } from "../floor/loadedFloor";
import { selectedSilo } from "../silo/selectedSilo";
import { selectedStation } from "../station/selectedStation";
import { selectedStorage } from "../storage/selectedStorage";
import { madeUpStrayWorkItem } from "../stray/fixtures/strayWorkItem";
import { selectedStray } from "../stray/selectedStray";
import { selectedTeamMember } from "../team/selectedTeamMember";
import App from "./App.vue";

const DEVELOPMENT_LINE_INDEX: number = 3;

function strayWorkItem(id: number, { projectPath, assignees = [], labels = [] }: { projectPath: string; assignees?: string[]; labels?: string[] }): StrayWorkItem {
  return madeUpStrayWorkItem(id, { project_path: projectPath, title: `Stray ${id}`, web_url: `https://gitlab.example/${id}`, assignees, labels });
}

function oreWorkItem(id: number, { noLineReason = { kind: NoLineReasonKind.NoMainLabel }, ...strayWorkItemParts }: { projectPath: string; assignees?: string[]; labels?: string[]; noLineReason?: NoLineReason }): OreWorkItem {
  return { ...strayWorkItem(id, strayWorkItemParts), no_line_reason: noLineReason };
}

/** The sample configuration with two clients, a parked tank on the development line, the ore, and a support line that ships by train from a factory of its own. */
function floorConfigurationWithEveryKindOfPlace(): FloorConfiguration {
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
function floorWithEveryKindOfPlace(): FloorSnapshot {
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
  developmentLineFloor.station_floors[1]!.floor_work_items[0]!.feature_ids = [1, 99];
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
    { feature_id: 4, title: "Empty", web_url: "https://gitlab.example/epics/4", released_work_item_count: 0, open_work_item_count: 0, not_started_work_item_count: 0, stuck_at: null },
    { feature_id: 5, title: "Planned", web_url: null, released_work_item_count: 0, open_work_item_count: 2, not_started_work_item_count: 2, stuck_at: null },
    { feature_id: 6, title: "Unknown step", web_url: null, released_work_item_count: 1, open_work_item_count: 1, not_started_work_item_count: 0, stuck_at: { line_key: "gone", step_label: "gone::step" } },
  );
  floorSnapshot.open_work_item_count = 30;
  floorSnapshot.parked_work_item_count = 1;
  floorSnapshot.off_floor_work_item_count = 5;
  return floorSnapshot;
}

/** The HTML of the first `tag` of the page, one tag a line, without the attributes Vue adds for scoped styles. */
async function renderedPart(tag: string): Promise<string | null> {
  const pageHtml: string = await renderToString(createSSRApp(App));
  const tagName: string = tag.split(" ")[0]!;
  const startIndex: number = pageHtml.search(new RegExp(`<${tag}`));
  if (startIndex === -1) {
    return null;
  }
  const endIndex: number = pageHtml.indexOf(`</${tagName}>`, startIndex) + `</${tagName}>`.length;
  return pageHtml.slice(startIndex, endIndex).replaceAll(/ data-v-[0-9a-f]+/g, "").replaceAll("><", ">\n<");
}

/** The whole panel beside the floor; null when none is open. */
function renderedPanel(): Promise<string | null> {
  return renderedPart("aside");
}

beforeEach((): void => {
  // In development the page installs a function on the window for the screenshot script.
  vi.stubGlobal("window", {});
  loadedFloorConfiguration.value = floorConfigurationWithEveryKindOfPlace();
  loadedFloorSnapshot.value = floorWithEveryKindOfPlace();
  loadedFloorLayout.value = layoutFloor(loadedFloorConfiguration.value, loadedFloorSnapshot.value);
  selectedStation.value = null;
  selectedStorage.value = null;
  selectedSilo.value = null;
  selectedStray.value = null;
  selectedFeature.value = null;
  selectedClient.value = null;
  selectedTeamMember.value = null;
});

describe("the page above the floor", (): void => {
  it("shows a card per feature, the client filter and the team member filter", async (): Promise<void> => {
    expect(await renderedPart("header")).toMatchSnapshot();
  });

  it("marks the chosen client, team member and feature card", async (): Promise<void> => {
    selectedClient.value = { kind: ClientChoiceKind.One, key: "south" };
    selectedTeamMember.value = "user-a";
    selectedFeature.value = "none";
    expect(await renderedPart("header")).toMatchSnapshot();
  });

  it("names the filters in the count of open work items", async (): Promise<void> => {
    selectedClient.value = { kind: ClientChoiceKind.Any };
    selectedFeature.value = "none";
    expect(await renderedPart('p class="open-summary"')).toMatchSnapshot();
  });
});

describe("the list of what can be selected, for the keyboard", (): void => {
  it("names every storage, station, silo, spill, parked tank and ore patch", async (): Promise<void> => {
    selectedStation.value = { lineKey: "development", stepLabel: "dev::review", workItemId: null };
    expect(await renderedPart('ul class="station-list"')).toMatchSnapshot();
  });
});

describe("the panel beside the floor", (): void => {
  it("is absent when nothing is selected", async (): Promise<void> => {
    expect(await renderedPanel()).toBeNull();
  });

  it("shows a bottleneck with its work items, highlighting the tapped one", async (): Promise<void> => {
    const tappedWorkItemId: number = floorWithEveryKindOfPlace().line_floors[DEVELOPMENT_LINE_INDEX]!.station_floors[1]!.floor_work_items[0]!.work_item_id;
    selectedStation.value = { lineKey: "development", stepLabel: "dev::review", workItemId: tappedWorkItemId };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("counts the work items of a station that do not match the filters", async (): Promise<void> => {
    selectedStation.value = { lineKey: "development", stepLabel: "dev::doing", workItemId: null };
    selectedClient.value = { kind: ClientChoiceKind.One, key: "north" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("names the storage before an idle first station", async (): Promise<void> => {
    const stationFloor: StationFloor = loadedFloorSnapshot.value!.line_floors[DEVELOPMENT_LINE_INDEX]!.station_floors[0]!;
    stationFloor.station_state = StationState.Idle;
    stationFloor.floor_work_items = [];
    selectedStation.value = { lineKey: "development", stepLabel: "dev::doing", workItemId: null };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("gives an idle station that is not the first of its line no storage", async (): Promise<void> => {
    const stationFloor: StationFloor = loadedFloorSnapshot.value!.line_floors[DEVELOPMENT_LINE_INDEX]!.station_floors[1]!;
    stationFloor.station_state = StationState.Idle;
    stationFloor.floor_work_items = [];
    selectedStation.value = { lineKey: "development", stepLabel: "dev::review", workItemId: null };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for a station the configuration does not have", async (): Promise<void> => {
    selectedStation.value = { lineKey: "development", stepLabel: "dev::gone", workItemId: null };
    expect(await renderedPanel()).toBeNull();
  });

  it("shows a storage with its work items in priority order", async (): Promise<void> => {
    selectedStorage.value = { lineKey: "development" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for the storage of a line that has none", async (): Promise<void> => {
    selectedStorage.value = { lineKey: "bugs" };
    expect(await renderedPanel()).toBeNull();
  });

  it("shows the rocket being loaded and the earlier launches of a silo", async (): Promise<void> => {
    selectedSilo.value = { lineKey: "development" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("speaks of departures for a line that ships by train", async (): Promise<void> => {
    selectedSilo.value = { lineKey: "support" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("shows the work items spilled beside a line", async (): Promise<void> => {
    selectedStray.value = { kind: FloorHitKind.Spill, lineKey: "development" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("counts the spilled work items that do not match the filters", async (): Promise<void> => {
    selectedStray.value = { kind: FloorHitKind.Spill, lineKey: "development" };
    selectedTeamMember.value = "user-a";
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("shows the work items of a parked tank", async (): Promise<void> => {
    selectedStray.value = { kind: FloorHitKind.Parked, lineKey: "development", label: "dev::stale" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for a parked tank the line does not have", async (): Promise<void> => {
    selectedStray.value = { kind: FloorHitKind.Parked, lineKey: "development", label: "dev::gone" };
    expect(await renderedPanel()).toBeNull();
  });

  it("shows the work items of an ore patch under their project", async (): Promise<void> => {
    selectedStray.value = { kind: FloorHitKind.Ore, name: "mobile" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for an ore patch that disappeared", async (): Promise<void> => {
    selectedStray.value = { kind: FloorHitKind.Ore, name: "gone" };
    expect(await renderedPanel()).toBeNull();
  });
});
