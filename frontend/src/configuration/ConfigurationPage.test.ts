// The page of the configuration rendered to HTML without a browser, after what a user does to it is done to its state.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import type { WrittenFloorConfiguration } from "../api/generated/WrittenFloorConfiguration";
import { HttpMethod } from "../api/HttpMethod";
import { FactoryFlow } from "../api/servedList/FactoryFlow";
import { Shipping } from "../api/servedList/Shipping";
import App from "../app/App.vue";
import type { PlacedFault } from "../api/generated/PlacedFault";
import { editedWrittenFloorConfiguration, saveEditedConfiguration } from "./editedConfiguration";
import { twoFactoryConfiguration } from "./fixtures/twoFactoryConfiguration";
import { leaveRefusedKeyInFieldWithMessage } from "./key/refusedKeysLeftInFields";
import { openedLineKeys } from "./line/openedLineKeys";
import { closeConfiguration, openConfiguration } from "./openedConfiguration";

const SHARED_ZONE_FAULT: PlacedFault = { message: "both in the zone A1", place: ["factories", 1, "zone"] };
const TRAIN_IN_ROWS_FAULT: PlacedFault = { message: "ships by train but its factory is a factory of rows", place: ["lines", "support", "ships_by"] };
const PLACE_COUNT_FAULT: PlacedFault = { message: "place_count must be at least 1", place: ["lines", "development", "steps", 0, "place_count"] };

const CLIENTS_FACTORY_INDEX: number = 1;
const UNPROCESSABLE_STATUS: number = 422;
const INTERNAL_ERROR_STATUS: number = 500;
const WHOLE_NUMBER_KEY: string = "10";
const WHOLE_NUMBER_KEY_FAULT: PlacedFault = { message: "a key cannot be a whole number", place: ["lines", "development", "key"] };

/** The configuration sent by the last save. */
let sentDocument: string | null = null;

/** Makes the back end hold the configuration of the tests, with these faults, and answer a save with this response. */
function backEndHolds({ placedFaults = [], saveResponse = Response.json({}) }: { placedFaults?: PlacedFault[]; saveResponse?: Response }): void {
  vi.stubGlobal("fetch", async (_path: string, request: RequestInit): Promise<Response> => {
    if (request.method === HttpMethod.PUT) {
      sentDocument = String(request.body);
      return saveResponse;
    }
    return Response.json({ saved_at: "2026-12-25T08:00:00Z", written_floor_configuration: twoFactoryConfiguration(), placed_faults: placedFaults });
  });
}

function refusalOf(placedFaults: PlacedFault[]): Response {
  return Response.json({ error_message: "The configuration was not saved: it has faults.", placed_faults: placedFaults }, { status: UNPROCESSABLE_STATUS });
}

async function renderedPage(): Promise<string> {
  const pageHtml: string = await renderToString(createSSRApp(App));
  return pageHtml.replaceAll(/ data-v-[0-9a-f]+/g, "").replaceAll(/<!--.*?-->/g, "");
}

/** The HTML of the field at the place, from its label to its faults. */
async function renderedField(placeId: string): Promise<string> {
  const pageHtml: string = await renderedPage();
  const startIndex: number = pageHtml.indexOf(`<div id="${placeId}"`);
  return pageHtml.slice(startIndex, pageHtml.indexOf("</div>", startIndex));
}

async function saveButtonHtml(): Promise<string | undefined> {
  return (await renderedPage()).match(/<button[^>]*class="main-action"[^>]*>/)?.[0];
}

beforeEach((): void => {
  // In development the page installs a function on the window for the screenshot script.
  vi.stubGlobal("window", {});
  sentDocument = null;
});

afterEach((): void => {
  closeConfiguration();
  vi.unstubAllGlobals();
});

describe("opening the configuration", (): void => {
  it("shows the zone of a factory", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    expect(await renderedField("place/factories/1/zone")).toContain('value="B1"');
  });

  it("shows which way the lines of a factory flow", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    expect(await renderedField("place/factories/1/flows")).toMatch(/<option[^>]* selected[^>]*>Down</);
  });

  it("shows a factory saying nothing of its direction as flowing right", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    expect(await renderedField("place/factories/0/flows")).toMatch(/<option[^>]* selected[^>]*>Right</);
  });

  it("offers no save before something changed", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    expect(await saveButtonHtml()).toContain("disabled");
  });

  it("shows a fault the stored configuration already has beside its field, in its opened line", async (): Promise<void> => {
    backEndHolds({ placedFaults: [PLACE_COUNT_FAULT] });
    await openConfiguration();
    expect(await renderedField("place/lines/development/steps/0/place_count")).toContain(PLACE_COUNT_FAULT.message);
  });

  it("tells why the configuration could not be loaded", async (): Promise<void> => {
    vi.spyOn(console, "error").mockImplementationOnce((): void => {});
    vi.stubGlobal("fetch", async (): Promise<Response> => Response.json({ error_message: "The configuration could not be loaded" }, { status: INTERNAL_ERROR_STATUS }));
    await openConfiguration();
    expect(await renderedPage()).toContain("The configuration could not be loaded");
  });
});

describe("editing a field", (): void => {
  it("offers to save the change", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    editedWrittenFloorConfiguration.value!.factories[CLIENTS_FACTORY_INDEX]!.zone = "C2";
    expect(await saveButtonHtml()).not.toContain("disabled");
  });

  it("sends the changed direction of a factory", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    editedWrittenFloorConfiguration.value!.factories[CLIENTS_FACTORY_INDEX]!.flows = FactoryFlow.Up;
    await saveEditedConfiguration();
    expect(JSON.parse(sentDocument!).factories[CLIENTS_FACTORY_INDEX]).toEqual({ name: "Clients", zone: "B1", flows: FactoryFlow.Up });
  });

  it("tells beside the vehicle that a factory of rows has no train", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    openedLineKeys.value.add("development");
    expect(await renderedField("place/lines/development/ships_by")).toContain("a limit of the drawing");
  });

  it("offers no vehicle for a line that feeds another", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    openedLineKeys.value.add("bugs");
    expect(await renderedPage()).not.toContain('id="place/lines/bugs/ships_by"');
  });

  it("offers to add an exit to a line shipping by train", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    openedLineKeys.value.add("support");
    expect(await renderedPage()).toMatch(/<section id="place\/lines\/support\/exits"[^>]*>(?:(?!<\/section>).)*\+ Add exit/s);
  });

  it("shows a refused key as it was typed, with the reason", async (): Promise<void> => {
    backEndHolds({ placedFaults: [PLACE_COUNT_FAULT] });
    await openConfiguration();
    leaveRefusedKeyInFieldWithMessage({ typedKey: WHOLE_NUMBER_KEY, placedFault: WHOLE_NUMBER_KEY_FAULT });
    expect(await renderedField("place/lines/development/key")).toMatch(new RegExp(`value="${WHOLE_NUMBER_KEY}".*${WHOLE_NUMBER_KEY_FAULT.message}`, "s"));
  });

  it("sends nothing while a key is refused", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    leaveRefusedKeyInFieldWithMessage({ typedKey: WHOLE_NUMBER_KEY, placedFault: WHOLE_NUMBER_KEY_FAULT });
    await saveEditedConfiguration();
    expect(sentDocument).toBeNull();
  });
});

describe("a refused save", (): void => {
  beforeEach(async (): Promise<void> => {
    backEndHolds({ saveResponse: refusalOf([SHARED_ZONE_FAULT]) });
    await openConfiguration();
    editedWrittenFloorConfiguration.value!.factories[CLIENTS_FACTORY_INDEX]!.zone = "A1";
    await saveEditedConfiguration();
  });

  it("shows the fault beside its field", async (): Promise<void> => {
    expect(await renderedField("place/factories/1/zone")).toContain(SHARED_ZONE_FAULT.message);
  });

  it("keeps what was typed", async (): Promise<void> => {
    expect(await renderedField("place/factories/1/zone")).toContain('value="A1"');
  });
});

describe("a factory of columns turned into one of rows", (): void => {
  beforeEach(async (): Promise<void> => {
    backEndHolds({ saveResponse: refusalOf([TRAIN_IN_ROWS_FAULT]) });
    await openConfiguration();
    editedWrittenFloorConfiguration.value!.factories[CLIENTS_FACTORY_INDEX]!.flows = undefined;
  });

  it("sends the train of its line for the back end to judge", async (): Promise<void> => {
    await saveEditedConfiguration();
    expect(JSON.parse(sentDocument!).lines.support.ships_by).toBe(Shipping.Train);
  });

  it("shows the refused train beside its field, in its opened line", async (): Promise<void> => {
    await saveEditedConfiguration();
    const vehicleField: string = await renderedField("place/lines/support/ships_by");
    expect(vehicleField).toMatch(/<option[^>]* selected[^>]*>Train<.*ships by train but its factory is a factory of rows/s);
  });
});

describe("a line shipping by train moved to a factory of rows", (): void => {
  it("still shows its train, with the reason why it cannot stay", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    openedLineKeys.value.add("support");
    editedWrittenFloorConfiguration.value!.lines.support!.factory = "Main";
    expect(await renderedField("place/lines/support/ships_by")).toMatch(/<option[^>]* selected[^>]*>Train<.*a limit of the drawing/s);
  });
});

describe("the priority between main labels", (): void => {
  const NOT_LISTED_FAULT: PlacedFault = { message: "cat::dev is listed twice", place: ["main_label_priority", 1] };
  const BLANK_MAIN_LABEL_FAULT: PlacedFault = { message: "a line needs a main label", place: ["lines", "development", "main_label"] };

  /** The HTML of the section of the priority list. */
  async function renderedPriority(): Promise<string> {
    const pageHtml: string = await renderedPage();
    const startIndex: number = pageHtml.indexOf("Priority between main labels");
    return pageHtml.slice(startIndex, pageHtml.indexOf("</section>", startIndex));
  }

  it("lists the main labels in the order in which they win", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    expect(await renderedPriority()).toMatch(/kind::bug.*cat::dev/s);
  });

  it("offers to add a main label of a line that is not listed", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    expect(await renderedPriority()).toMatch(/<option[^>]*value="cat::support"/);
  });

  it("offers no main label already listed", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    expect(await renderedPriority()).not.toMatch(/<option[^>]*value="cat::dev"/);
  });

  it("shows a fault of one position on its entry", async (): Promise<void> => {
    backEndHolds({ placedFaults: [NOT_LISTED_FAULT] });
    await openConfiguration();
    expect(await renderedPriority()).toMatch(new RegExp(`id="place/main_label_priority/1"(?:(?!</li>).)*${NOT_LISTED_FAULT.message}`, "s"));
  });

  it("shows the fault of a main label beside its field", async (): Promise<void> => {
    backEndHolds({ placedFaults: [BLANK_MAIN_LABEL_FAULT] });
    await openConfiguration();
    expect(await renderedField("place/lines/development/main_label")).toContain(BLANK_MAIN_LABEL_FAULT.message);
  });

  it("is not shown when there is nothing to order", async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    editedWrittenFloorConfiguration.value!.main_label_priority = [];
    for (const writtenLine of Object.values(editedWrittenFloorConfiguration.value!.lines)) {
      writtenLine.main_label = "cat::dev";
    }
    expect(await renderedPage()).not.toContain("Priority between main labels");
  });
});

describe("a successful save", (): void => {
  beforeEach(async (): Promise<void> => {
    backEndHolds({});
    await openConfiguration();
    editedWrittenFloorConfiguration.value!.lines.development!.name = "Building";
    await saveEditedConfiguration();
  });

  it("sends the whole configuration", (): void => {
    const expectedWrittenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    expectedWrittenFloorConfiguration.lines.development!.name = "Building";
    expect(JSON.parse(sentDocument!)).toEqual(expectedWrittenFloorConfiguration);
  });

  it("says that the configuration is saved", async (): Promise<void> => {
    expect(await renderedPage()).toContain('role="status">Saved</p>');
  });

  it("stops saying so at the next change", async (): Promise<void> => {
    editedWrittenFloorConfiguration.value!.lines.development!.name = "Making";
    expect(await renderedPage()).toContain('role="status"></p>');
  });
});
