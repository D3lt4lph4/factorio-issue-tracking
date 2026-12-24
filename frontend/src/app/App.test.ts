// The page rendered to HTML without a browser and compared with recorded HTML: texts, structure and classes, not colours, sizes or taps.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StrayItem } from "../api/generated/StrayItem";
import { selectedClient } from "../client/selectedClient";
import { selectedFeature } from "../feature/selectedFeature";
import sampleFactory from "../floor/layout/fixtures/sampleFactory.json";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { layoutFloor } from "../floor/layout/floorLayout";
import { loadedFactory, loadedFloorLayout, loadedFloorSnapshot } from "../floor/loadedFloor";
import { selectedSilo } from "../silo/selectedSilo";
import { selectedStation } from "../station/selectedStation";
import { selectedStorage } from "../storage/selectedStorage";
import { selectedStray } from "../stray/selectedStray";
import { selectedTeamMember } from "../team/selectedTeamMember";
import App from "./App.vue";

function strayItem(id: number, projectPath: string, assignees: string[], labels: string[]): StrayItem {
  return {
    work_item_id: id,
    iid: id,
    project_path: projectPath,
    title: `Stray ${id}`,
    web_url: `https://gitlab.example/${id}`,
    assignees,
    features: [],
    client: null,
    labels,
    updated_at: "2026-11-03T09:00:00Z",
  };
}

/** The sample configuration with two clients, a parked tank on the development line and a support line that ships by train. */
function factoryWithEveryKindOfPlace(): Factory {
  const factory = structuredClone(sampleFactory) as Factory;
  const development = factory.lines[3]!;
  development.parked = [{ name: "Stale", label: "dev::stale" }];
  development.category = "cat::dev";
  factory.lines.push({
    ...structuredClone(development),
    key: "support",
    name: "Support",
    steps: [{ name: "Answer", label: "support::answer", places: 1, expected_days: 1, requires: [] }],
    storage: null,
    parked: [],
    ships_by: "train",
  });
  factory.ore = true;
  factory.clients = [
    { key: "north", name: "North", label: "North", projects: [] },
    { key: "south", name: "South", label: "South", projects: [] },
  ];
  return factory;
}

/** The sample floor, at most three work items a place, with spilled and parked items, ore, a loading rocket and a loading train. */
function floorWithEveryKindOfPlace(): FloorSnapshot {
  const floorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
  for (const lineFloor of floorSnapshot.lines) {
    for (const stationFloor of lineFloor.stations) {
      stationFloor.items = stationFloor.items.slice(0, 3);
    }
  }
  const development = floorSnapshot.lines[3]!;
  development.storage!.items = development.storage!.items.slice(0, 3);
  development.stations[0]!.items[0]!.client = "north";
  development.stations[0]!.items[0]!.features = [];
  development.stations[1]!.items[0]!.warnings = [{ kind: "no_reviewer", repository: "group/api" }];
  development.stations[1]!.items[0]!.features = [1, 99];
  development.stations[1]!.items[0]!.merge_requests = [
    { repository: "api", web_url: "https://gitlab.example/mr/1", reviewers: [] },
    { repository: "web", web_url: "https://gitlab.example/mr/2", reviewers: ["user-a", "user-b"] },
  ];
  development.stations[1]!.items[1]!.assignees = [];
  development.spilled = [strayItem(901, "acme/app", ["user-a"], ["cat::dev"]), strayItem(902, "acme/web", [], [])];
  development.parked = [{ name: "Stale", label: "dev::stale", items: [strayItem(903, "acme/app", ["user-spare"], ["dev::stale"])] }];
  development.silo = {
    loading: { title: "", start_date: "2026-12-07", due_date: "2026-12-18", count: 1 },
    loading_items: [
      { work_item_id: 950, iid: 950, project_path: "acme/app", title: "Closed", web_url: "https://gitlab.example/950", assignees: ["user-a"], closed_at: "2026-12-10T09:00:00Z" },
    ],
    launched: [{ title: "", start_date: "2026-11-22", due_date: "2026-12-06", count: 4 }],
    total: 5,
  };
  floorSnapshot.lines.push({
    ...structuredClone(development),
    key: "support",
    stations: [{ step_label: "support::answer", state: "idle", belt: "moving", items: [], lacking_requirement: 0 }],
    storage: null,
    spilled: [],
    parked: [],
  });
  floorSnapshot.ore = [
    {
      name: "mobile",
      count: 3,
      items: [strayItem(910, "acme/mobile/web", [], []), strayItem(911, "acme/mobile/app", ["user-a"], ["bug"]), strayItem(912, "acme/mobile/app", [], [])],
    },
  ];
  floorSnapshot.features.push(
    { feature_id: 4, title: "Empty", web_url: "https://gitlab.example/epics/4", released: 0, open: 0, not_started: 0, stuck: null },
    { feature_id: 5, title: "Planned", web_url: null, released: 0, open: 2, not_started: 2, stuck: null },
    { feature_id: 6, title: "Unknown step", web_url: null, released: 1, open: 1, not_started: 0, stuck: { line_key: "gone", step_label: "gone::step" } },
  );
  floorSnapshot.open = 30;
  floorSnapshot.parked = 1;
  floorSnapshot.off_floor = 5;
  return floorSnapshot;
}

/** The HTML of the first `tag` of the page, one tag a line, without the attributes Vue adds for scoped styles. */
async function renderedPart(tag: "aside" | "header" | 'ul class="station-list"' | 'p class="open-summary"'): Promise<string | null> {
  const pageHtml = await renderToString(createSSRApp(App));
  const tagName = tag.split(" ")[0]!;
  const start = pageHtml.search(new RegExp(`<${tag}`));
  if (start === -1) {
    return null;
  }
  const end = pageHtml.indexOf(`</${tagName}>`, start) + `</${tagName}>`.length;
  return pageHtml.slice(start, end).replaceAll(/ data-v-[0-9a-f]+/g, "").replaceAll("><", ">\n<");
}

/** The whole panel beside the floor; null when none is open. */
function renderedPanel(): Promise<string | null> {
  return renderedPart("aside");
}

beforeEach(() => {
  // In development the page installs a function on the window for the screenshot script.
  vi.stubGlobal("window", {});
  loadedFactory.value = factoryWithEveryKindOfPlace();
  loadedFloorSnapshot.value = floorWithEveryKindOfPlace();
  loadedFloorLayout.value = layoutFloor(loadedFactory.value, loadedFloorSnapshot.value);
  selectedStation.value = null;
  selectedStorage.value = null;
  selectedSilo.value = null;
  selectedStray.value = null;
  selectedFeature.value = null;
  selectedClient.value = null;
  selectedTeamMember.value = null;
});

describe("the page above the floor", () => {
  it("shows a card per feature, the client filter and the team member filter", async () => {
    expect(await renderedPart("header")).toMatchSnapshot();
  });

  it("marks the chosen client and the chosen team member", async () => {
    selectedClient.value = { kind: "one", key: "south" };
    selectedTeamMember.value = "user-a";
    selectedFeature.value = "none";
    expect(await renderedPart("header")).toMatchSnapshot();
  });

  it("names the filters in the count of open work items", async () => {
    selectedClient.value = { kind: "any" };
    selectedFeature.value = "none";
    expect(await renderedPart('p class="open-summary"')).toMatchSnapshot();
  });
});

describe("the list of what can be selected, for the keyboard", () => {
  it("names every storage, station, silo, spill, parked tank and ore patch", async () => {
    selectedStation.value = { lineKey: "development", stepLabel: "dev::review", workItemId: null };
    expect(await renderedPart('ul class="station-list"')).toMatchSnapshot();
  });
});

describe("the panel beside the floor", () => {
  it("is absent when nothing is selected", async () => {
    expect(await renderedPanel()).toBeNull();
  });

  it("shows a bottleneck with its work items, highlighting the tapped one", async () => {
    const tappedWorkItemId = floorWithEveryKindOfPlace().lines[3]!.stations[1]!.items[0]!.work_item_id;
    selectedStation.value = { lineKey: "development", stepLabel: "dev::review", workItemId: tappedWorkItemId };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("counts the work items of a station that do not match the filters", async () => {
    selectedStation.value = { lineKey: "development", stepLabel: "dev::doing", workItemId: null };
    selectedClient.value = { kind: "one", key: "north" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("names the storage before an idle first station", async () => {
    const stationFloor = loadedFloorSnapshot.value!.lines[3]!.stations[0]!;
    stationFloor.state = "idle";
    stationFloor.items = [];
    selectedStation.value = { lineKey: "development", stepLabel: "dev::doing", workItemId: null };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("gives an idle station that is not the first of its line no storage", async () => {
    const stationFloor = loadedFloorSnapshot.value!.lines[3]!.stations[1]!;
    stationFloor.state = "idle";
    stationFloor.items = [];
    selectedStation.value = { lineKey: "development", stepLabel: "dev::review", workItemId: null };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for a station the configuration does not have", async () => {
    selectedStation.value = { lineKey: "development", stepLabel: "dev::gone", workItemId: null };
    expect(await renderedPanel()).toBeNull();
  });

  it("shows a storage with its work items in priority order", async () => {
    selectedStorage.value = { lineKey: "development" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for the storage of a line that has none", async () => {
    selectedStorage.value = { lineKey: "bugs" };
    expect(await renderedPanel()).toBeNull();
  });

  it("shows the rocket being loaded and the earlier launches of a silo", async () => {
    selectedSilo.value = { lineKey: "development" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("speaks of departures for a line that ships by train", async () => {
    selectedSilo.value = { lineKey: "support" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("shows the items spilled beside a line", async () => {
    selectedStray.value = { kind: "spill", lineKey: "development" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("counts the spilled items that do not match the filters", async () => {
    selectedStray.value = { kind: "spill", lineKey: "development" };
    selectedTeamMember.value = "user-a";
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("shows the items of a parked tank", async () => {
    selectedStray.value = { kind: "parked", lineKey: "development", label: "dev::stale" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for a parked tank the line does not have", async () => {
    selectedStray.value = { kind: "parked", lineKey: "development", label: "dev::gone" };
    expect(await renderedPanel()).toBeNull();
  });

  it("shows the items of an ore patch under their project", async () => {
    selectedStray.value = { kind: "ore", name: "mobile" };
    expect(await renderedPanel()).toMatchSnapshot();
  });

  it("is absent for an ore patch that disappeared", async () => {
    selectedStray.value = { kind: "ore", name: "gone" };
    expect(await renderedPanel()).toBeNull();
  });
});
