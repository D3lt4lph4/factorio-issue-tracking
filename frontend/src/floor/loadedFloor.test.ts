import { type Mock, afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { everyPartFloor } from "./layout/fixtures/everyPartFloor";
import { KeptMainFactory } from "./layout/fixtures/KeptMainFactory";
import type { FloorConfigurationWithSnapshot } from "./layout/fixtures/madeUpFloor";
import type { FloorLayout } from "./layout/floorLayout";
import { configurationIsFaulty, loadedFloorConfiguration, loadedFloorLayout, loadedFloorSnapshot, loadError, loadFloor, reloadFloorSnapshot } from "./loadedFloor";
import type { LineFloor } from "../api/generated/LineFloor";
import type { RowLayout } from "./layout/line/lineLayout";

const SERVICE_UNAVAILABLE_STATUS: number = 503;
const INTERNAL_ERROR_STATUS: number = 500;
const MISSING_LINE_MESSAGE: string = 'the floor snapshot has no entry for the line "design": the configuration changed on the server, reload the page';

function designFloorConfigurationAndSnapshot(): { floorConfiguration: FloorConfiguration; floorSnapshot: FloorSnapshot } {
  return everyPartFloor({ mainFactory: KeptMainFactory.WithoutOre, columnsDown: false, columnsUp: false });
}

function floorSnapshotWithoutDesignLine(): FloorSnapshot {
  const { floorSnapshot }: FloorConfigurationWithSnapshot = designFloorConfigurationAndSnapshot();
  return { ...floorSnapshot, line_floors: floorSnapshot.line_floors.filter(({ key }: LineFloor): boolean => key !== "design") };
}

/** Makes the back end answer with this configuration and this floor snapshot. */
function backEndAnswers(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): void {
  vi.stubGlobal("fetch", async (path: string): Promise<Response> => Response.json(path === "/api/floor-configuration" ? floorConfiguration : floorSnapshot));
}

const consoleError: Mock<typeof console.error> = vi.spyOn(console, "error");

beforeEach((): void => {
  consoleError.mockReset();
  loadedFloorConfiguration.value = null;
  loadedFloorSnapshot.value = null;
  loadedFloorLayout.value = null;
  loadError.value = null;
});

afterEach((): void => {
  vi.unstubAllGlobals();
});

describe("loading the floor", (): void => {
  it("lays out the floor without an error when the snapshot has every configured line", async (): Promise<void> => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = designFloorConfigurationAndSnapshot();
    backEndAnswers(floorConfiguration, floorSnapshot);
    await loadFloor();
    expect(loadedFloorLayout.value?.rows.map(({ lineKey }: RowLayout): string => lineKey)).toContain("design");
    expect(loadError.value).toBeNull();
    expect(consoleError).not.toHaveBeenCalled();
  });

  it("tells the user which configured line the snapshot lacks", async (): Promise<void> => {
    backEndAnswers(designFloorConfigurationAndSnapshot().floorConfiguration, floorSnapshotWithoutDesignLine());
    await loadFloor();
    expect(loadError.value).toBe(MISSING_LINE_MESSAGE);
  });

  it("tells that there is no floor because of the configuration when the back end answers so", async (): Promise<void> => {
    vi.stubGlobal("fetch", async (): Promise<Response> => Response.json({ error_message: "the stored configuration has faults" }, { status: SERVICE_UNAVAILABLE_STATUS }));
    await loadFloor();
    expect(configurationIsFaulty.value).toBe(true);
  });

  it("does not blame the configuration for another failure", async (): Promise<void> => {
    vi.stubGlobal("fetch", async (): Promise<Response> => Response.json({ error_message: "The floor could not be loaded" }, { status: INTERNAL_ERROR_STATUS }));
    await loadFloor();
    expect(configurationIsFaulty.value).toBe(false);
  });

  it("writes to the console that laying out the floor failed", async (): Promise<void> => {
    backEndAnswers(designFloorConfigurationAndSnapshot().floorConfiguration, floorSnapshotWithoutDesignLine());
    await loadFloor();
    expect(consoleError).toHaveBeenCalledExactlyOnceWith(
      "Loading the configuration and the floor snapshot, and laying out the floor, failed:",
      new Error(MISSING_LINE_MESSAGE),
    );
  });
});

describe("reloading the floor snapshot", (): void => {
  beforeEach(async (): Promise<void> => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = designFloorConfigurationAndSnapshot();
    backEndAnswers(floorConfiguration, floorSnapshot);
    await loadFloor();
    backEndAnswers(floorConfiguration, floorSnapshotWithoutDesignLine());
  });

  it("tells the user which configured line the snapshot lacks", async (): Promise<void> => {
    await reloadFloorSnapshot();
    expect(loadError.value).toBe(MISSING_LINE_MESSAGE);
  });

  it("keeps the floor shown before when the new one cannot be laid out", async (): Promise<void> => {
    const floorSnapshotBefore: FloorSnapshot | null = loadedFloorSnapshot.value;
    const floorLayoutBefore: FloorLayout | null = loadedFloorLayout.value;
    await reloadFloorSnapshot();
    expect(loadedFloorSnapshot.value).toBe(floorSnapshotBefore);
    expect(loadedFloorLayout.value).toBe(floorLayoutBefore);
  });

  it("writes to the console that laying out the floor failed", async (): Promise<void> => {
    await reloadFloorSnapshot();
    expect(consoleError).toHaveBeenCalledExactlyOnceWith("Reloading the floor snapshot and laying out the floor failed:", new Error(MISSING_LINE_MESSAGE));
  });
});
