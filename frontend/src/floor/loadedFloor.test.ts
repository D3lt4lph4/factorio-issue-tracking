import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { everyPartFloor } from "./layout/fixtures/everyPartFloor";
import { configurationIsFaulty, loadedFloorConfiguration, loadedFloorLayout, loadedFloorSnapshot, loadError, loadFloor, reloadFloorSnapshot } from "./loadedFloor";

const MISSING_LINE_MESSAGE = 'the floor snapshot has no entry for the line "design": the configuration changed on the server, reload the page';

function designFloorConfigurationAndSnapshot(): { floorConfiguration: FloorConfiguration; floorSnapshot: FloorSnapshot } {
  return everyPartFloor({ mainLines: true, columnsDown: false, columnsUp: false, ore: false });
}

function floorSnapshotWithoutDesignLine(): FloorSnapshot {
  const { floorSnapshot } = designFloorConfigurationAndSnapshot();
  return { ...floorSnapshot, line_floors: floorSnapshot.line_floors.filter(({ key }) => key !== "design") };
}

/** Makes the back end answer with this configuration and this floor snapshot. */
function backEndAnswers(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): void {
  vi.stubGlobal("fetch", async (path: string) => Response.json(path === "/api/floor-configuration" ? floorConfiguration : floorSnapshot));
}

const consoleError = vi.spyOn(console, "error");

beforeEach(() => {
  consoleError.mockReset();
  loadedFloorConfiguration.value = null;
  loadedFloorSnapshot.value = null;
  loadedFloorLayout.value = null;
  loadError.value = null;
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("loading the floor", () => {
  it("lays out the floor without an error when the snapshot has every configured line", async () => {
    const { floorConfiguration, floorSnapshot } = designFloorConfigurationAndSnapshot();
    backEndAnswers(floorConfiguration, floorSnapshot);
    await loadFloor();
    expect(loadedFloorLayout.value?.rows.map(({ lineKey }) => lineKey)).toContain("design");
    expect(loadError.value).toBeNull();
    expect(consoleError).not.toHaveBeenCalled();
  });

  it("tells the user which configured line the snapshot lacks", async () => {
    backEndAnswers(designFloorConfigurationAndSnapshot().floorConfiguration, floorSnapshotWithoutDesignLine());
    await loadFloor();
    expect(loadError.value).toBe(MISSING_LINE_MESSAGE);
  });

  it("tells that there is no floor because of the configuration when the back end answers so", async () => {
    vi.stubGlobal("fetch", async () => Response.json({ error: "the stored configuration has faults" }, { status: 503 }));
    await loadFloor();
    expect(configurationIsFaulty.value).toBe(true);
  });

  it("does not blame the configuration for another failure", async () => {
    vi.stubGlobal("fetch", async () => Response.json({ error: "The floor could not be loaded" }, { status: 500 }));
    await loadFloor();
    expect(configurationIsFaulty.value).toBe(false);
  });

  it("writes to the console that laying out the floor failed", async () => {
    backEndAnswers(designFloorConfigurationAndSnapshot().floorConfiguration, floorSnapshotWithoutDesignLine());
    await loadFloor();
    expect(consoleError).toHaveBeenCalledExactlyOnceWith(
      "Loading the configuration and the floor snapshot, and laying out the floor, failed:",
      new Error(MISSING_LINE_MESSAGE),
    );
  });
});

describe("reloading the floor snapshot", () => {
  beforeEach(async () => {
    const { floorConfiguration, floorSnapshot } = designFloorConfigurationAndSnapshot();
    backEndAnswers(floorConfiguration, floorSnapshot);
    await loadFloor();
    backEndAnswers(floorConfiguration, floorSnapshotWithoutDesignLine());
  });

  it("tells the user which configured line the snapshot lacks", async () => {
    await reloadFloorSnapshot();
    expect(loadError.value).toBe(MISSING_LINE_MESSAGE);
  });

  it("keeps the floor shown before when the new one cannot be laid out", async () => {
    const floorSnapshotBefore = loadedFloorSnapshot.value;
    const floorLayoutBefore = loadedFloorLayout.value;
    await reloadFloorSnapshot();
    expect(loadedFloorSnapshot.value).toBe(floorSnapshotBefore);
    expect(loadedFloorLayout.value).toBe(floorLayoutBefore);
  });

  it("writes to the console that laying out the floor failed", async () => {
    await reloadFloorSnapshot();
    expect(consoleError).toHaveBeenCalledExactlyOnceWith("Reloading the floor snapshot and laying out the floor failed:", new Error(MISSING_LINE_MESSAGE));
  });
});
