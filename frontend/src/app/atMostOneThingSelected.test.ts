// The invariant "at most one thing selected" of the model (`model/model.toml`), checked after every short sequence of the actions that change the selection.
// Each action goes through the page itself, rendered without a browser: what the floor, a panel or the configuration page tells it is told by that very component.
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { type Component, type ComponentPublicInstance, type App as VueApp, createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import ConfigurationPage from "../configuration/ConfigurationPage.vue";
import { closeConfiguration, configurationIsOpened } from "../configuration/openedConfiguration";
import FactoryFloor from "../floor/FactoryFloor.vue";
import { FloorHitKind } from "../floor/layout/FloorHitKind";
import { layoutFloor } from "../floor/layout/floorLayout";
import type { FloorHit } from "../floor/layout/hitTest";
import { loadedFloorConfiguration, loadedFloorLayout, loadedFloorSnapshot } from "../floor/loadedFloor";
import { selectedSilo } from "../silo/selectedSilo";
import SiloPanel from "../silo/SiloPanel.vue";
import { selectedStation } from "../station/selectedStation";
import StationPanel from "../station/StationPanel.vue";
import { selectedStorage } from "../storage/selectedStorage";
import StoragePanel from "../storage/StoragePanel.vue";
import { selectedStray } from "../stray/selectedStray";
import StrayPanel from "../stray/StrayPanel.vue";
import App from "./App.vue";
import { floorConfigurationWithEveryKindOfPlace, floorWithEveryKindOfPlace } from "./fixtures/floorWithEveryKindOfPlace";

const LONGEST_SEQUENCE_LENGTH: number = 3;
const TIME_LIMIT_IN_MILLISECONDS: number = 120_000;
const PANELS: readonly Component[] = [StationPanel, StoragePanel, SiloPanel, StrayPanel];

/** One of each kind that can be tapped; it does not compile when a kind is missing. */
const TAPPED_THINGS: { readonly [Kind in FloorHitKind]: Extract<FloorHit, { kind: Kind }> } = {
  [FloorHitKind.Station]: { kind: FloorHitKind.Station, lineKey: "development", stepLabel: "dev::review", workItemId: null },
  [FloorHitKind.Storage]: { kind: FloorHitKind.Storage, lineKey: "development" },
  [FloorHitKind.Silo]: { kind: FloorHitKind.Silo, lineKey: "development" },
  [FloorHitKind.Spill]: { kind: FloorHitKind.Spill, lineKey: "development" },
  [FloorHitKind.Parked]: { kind: FloorHitKind.Parked, lineKey: "development", label: "dev::stale" },
  [FloorHitKind.Ore]: { kind: FloorHitKind.Ore, name: "mobile" },
};

/** An action of the model that changes the selection. */
interface SelectionAction {
  description: string;
  /** Its precondition in the model. */
  isAllowed: () => boolean;
  act: () => Promise<void>;
}

const SELECTION_ACTIONS: readonly SelectionAction[] = [
  ...Object.values(TAPPED_THINGS).map((tappedThing: FloorHit): SelectionAction => tapOnFloor(`tap the ${tappedThing.kind}`, tappedThing)),
  tapOnFloor("tap the ground", null),
  { description: "close the panel", isAllowed: (): boolean => selectedThings().length > 0, act: closePanel },
  { description: "read the floor of the saved configuration", isAllowed: (): boolean => true, act: saveConfiguration },
];

function tapOnFloor(description: string, tappedThing: FloorHit | null): SelectionAction {
  return {
    description,
    isAllowed: (): boolean => true,
    act: async (): Promise<void> => {
      const [factoryFloor]: ComponentPublicInstance[] = await renderedComponents([FactoryFloor]);
      factoryFloor!.$emit("select", tappedThing);
    },
  };
}

async function closePanel(): Promise<void> {
  const [openPanel]: ComponentPublicInstance[] = await renderedComponents(PANELS);
  openPanel!.$emit("close");
}

/** From the floor: the configuration is shown and saved, the floor read again, and the configuration left. */
async function saveConfiguration(): Promise<void> {
  configurationIsOpened.value = true;
  const [configurationPage]: ComponentPublicInstance[] = await renderedComponents([ConfigurationPage]);
  const earlierFloorConfiguration: FloorConfiguration | null = loadedFloorConfiguration.value;
  configurationPage!.$emit("saved");
  await vi.waitUntil((): boolean => loadedFloorConfiguration.value !== earlierFloorConfiguration, { interval: 1 });
  closeConfiguration();
}

/** Renders the page as it now is, and returns those of its components that are one of these, able to tell the page what the user does. */
async function renderedComponents(components: readonly Component[]): Promise<ComponentPublicInstance[]> {
  const foundComponents: ComponentPublicInstance[] = [];
  const page: VueApp = createSSRApp(App);
  page.mixin({
    created(this: ComponentPublicInstance): void {
      if (components.includes(this.$.type as Component)) {
        foundComponents.push(this);
      }
    },
  });
  await renderToString(page);
  return foundComponents;
}

/** The station, storage, silo and stray work items now selected. */
function selectedThings(): object[] {
  const selections: (object | null)[] = [selectedStation.value, selectedStorage.value, selectedSilo.value, selectedStray.value];
  return selections.filter((selection: object | null): selection is object => selection !== null);
}

function selectNothing(): void {
  selectedStation.value = null;
  selectedStorage.value = null;
  selectedSilo.value = null;
  selectedStray.value = null;
}

/** Every sequence of that many actions. */
function everySequence(length: number): SelectionAction[][] {
  if (length === 0) {
    return [[]];
  }
  return everySequence(length - 1).flatMap((sequence: SelectionAction[]): SelectionAction[][] => SELECTION_ACTIONS.map((selectionAction: SelectionAction): SelectionAction[] => [...sequence, selectionAction]));
}

beforeEach((): void => {
  const floorConfiguration: FloorConfiguration = floorConfigurationWithEveryKindOfPlace();
  const floorSnapshot: FloorSnapshot = floorWithEveryKindOfPlace();
  // In development the page installs a function on the window for the screenshot script.
  vi.stubGlobal("window", {});
  vi.stubGlobal("fetch", async (path: string): Promise<Response> => Response.json(path === "/api/floor-configuration" ? floorConfiguration : floorSnapshot));
  loadedFloorConfiguration.value = floorConfiguration;
  loadedFloorSnapshot.value = floorSnapshot;
  loadedFloorLayout.value = layoutFloor(floorConfiguration, floorSnapshot);
});

afterEach((): void => {
  selectNothing();
  closeConfiguration();
  vi.unstubAllGlobals();
});

it("has at most one thing selected after every short sequence of taps, closed panels and saved configurations", async (): Promise<void> => {
  let stepWithSelectionCount: number = 0;
  let stepWithoutSelectionCount: number = 0;
  // The selection is checked after each step, so the longest sequences check the shorter ones too.
  const sequences: SelectionAction[][] = everySequence(LONGEST_SEQUENCE_LENGTH);
  for (const sequence of sequences) {
    selectNothing();
    const doneActions: string[] = [];
    for (const selectionAction of sequence) {
      // What cannot be done now is passed over; the rest of the sequence still follows.
      if (!selectionAction.isAllowed()) {
        continue;
      }
      await selectionAction.act();
      doneActions.push(selectionAction.description);
      const selectedNow: object[] = selectedThings();
      expect(selectedNow.length, `selected after "${doneActions.join('", then "')}": ${JSON.stringify(selectedNow)}`).toBeLessThanOrEqual(1);
      if (selectedNow.length === 1) {
        stepWithSelectionCount += 1;
      } else {
        stepWithoutSelectionCount += 1;
      }
    }
  }
  console.log(`at most one thing selected: ${sequences.length} sequences, ${stepWithSelectionCount} steps with one thing selected, ${stepWithoutSelectionCount} with none`);
  expect(stepWithSelectionCount).toBeGreaterThan(0);
  expect(stepWithoutSelectionCount).toBeGreaterThan(0);
}, TIME_LIMIT_IN_MILLISECONDS);
