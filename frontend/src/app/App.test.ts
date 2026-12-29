// The page rendered to HTML without a browser and compared with recorded HTML: texts, structure and classes, not colours, sizes or taps.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import type { StationFloor } from "../api/generated/StationFloor";
import { StationState } from "../api/servedList/StationState";
import { selectedClient } from "../client/selectedClient";
import { selectedFeature } from "../feature/selectedFeature";
import { ClientChoiceKind } from "../floor/ClientChoiceKind";
import { FeatureChoiceKind } from "../floor/FeatureChoiceKind";
import { FloorHitKind } from "../floor/layout/FloorHitKind";
import { layoutFloor } from "../floor/layout/floorLayout";
import { loadedFloorConfiguration, loadedFloorLayout, loadedFloorSnapshot } from "../floor/loadedFloor";
import { selectedSilo } from "../silo/selectedSilo";
import { selectedStation } from "../station/selectedStation";
import { selectedStorage } from "../storage/selectedStorage";
import { selectedStray } from "../stray/selectedStray";
import { selectedTeamMember } from "../team/selectedTeamMember";
import App from "./App.vue";
import { DEVELOPMENT_LINE_INDEX, floorConfigurationWithEveryKindOfPlace, floorWithEveryKindOfPlace } from "./fixtures/floorWithEveryKindOfPlace";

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
    selectedFeature.value = { kind: FeatureChoiceKind.None };
    expect(await renderedPart("header")).toMatchSnapshot();
  });

  it("names the filters in the count of open work items", async (): Promise<void> => {
    selectedClient.value = { kind: ClientChoiceKind.Any };
    selectedFeature.value = { kind: FeatureChoiceKind.None };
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
