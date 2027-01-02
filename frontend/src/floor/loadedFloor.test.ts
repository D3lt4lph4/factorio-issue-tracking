import { type Mock, afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FloorPlan } from "../api/generated/FloorPlan";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { everyPartFloor } from "./layout/fixtures/everyPartFloor";
import { KeptMainFactory } from "./layout/fixtures/KeptMainFactory";
import type { FloorPlanWithSnapshot } from "./layout/fixtures/madeUpFloor";
import type { FloorLayout } from "./layout/floorLayout";
import { loadedFloorPlan, loadedFloorLayout, loadedFloorSnapshot, loadError, loadFloor, reloadFloorSnapshot } from "./loadedFloor";
import type { LineFloor } from "../api/generated/LineFloor";
import type { RowLayout } from "./layout/line/lineLayout";

const INTERNAL_ERROR_STATUS: number = 500;
const MISSING_LINE_MESSAGE: string = 'the floor snapshot has no entry for the line "design": the configuration changed on the server, reload the page';

function designFloorPlanAndSnapshot(): { floorPlan: FloorPlan; floorSnapshot: FloorSnapshot } {
  return everyPartFloor({ mainFactory: KeptMainFactory.WithoutOre, columnsDown: false, columnsUp: false });
}

function floorSnapshotWithoutDesignLine(): FloorSnapshot {
  const { floorSnapshot }: FloorPlanWithSnapshot = designFloorPlanAndSnapshot();
  return { ...floorSnapshot, line_floors: floorSnapshot.line_floors.filter(({ key }: LineFloor): boolean => key !== "design") };
}

/** Makes the back end answer with this floor plan and this floor snapshot. */
function backEndAnswers(floorPlan: FloorPlan, floorSnapshot: FloorSnapshot): void {
  vi.stubGlobal("fetch", async (path: string): Promise<Response> => Response.json(path === "/api/floor-configuration?only=floor-plan" ? floorPlan : floorSnapshot));
}

const consoleError: Mock<typeof console.error> = vi.spyOn(console, "error");

beforeEach((): void => {
  consoleError.mockReset();
  loadedFloorPlan.value = null;
  loadedFloorSnapshot.value = null;
  loadedFloorLayout.value = null;
  loadError.value = null;
});

afterEach((): void => {
  vi.unstubAllGlobals();
});

describe("loading the floor", (): void => {
  it("lays out the floor without an error when the snapshot has every configured line", async (): Promise<void> => {
    const { floorPlan, floorSnapshot }: FloorPlanWithSnapshot = designFloorPlanAndSnapshot();
    backEndAnswers(floorPlan, floorSnapshot);
    await loadFloor();
    expect(loadedFloorLayout.value?.rows.map(({ lineKey }: RowLayout): string => lineKey)).toContain("design");
    expect(loadError.value).toBeNull();
    expect(consoleError).not.toHaveBeenCalled();
  });

  it("tells the user which configured line the snapshot lacks", async (): Promise<void> => {
    backEndAnswers(designFloorPlanAndSnapshot().floorPlan, floorSnapshotWithoutDesignLine());
    await loadFloor();
    expect(loadError.value).toBe(MISSING_LINE_MESSAGE);
  });

  it("tells the user the message of a back end that fails", async (): Promise<void> => {
    vi.stubGlobal("fetch", async (): Promise<Response> => Response.json({ error_message: "The floor could not be loaded" }, { status: INTERNAL_ERROR_STATUS }));
    await loadFloor();
    expect(loadError.value).toBe("The floor could not be loaded");
  });

  it("writes to the console that laying out the floor failed", async (): Promise<void> => {
    backEndAnswers(designFloorPlanAndSnapshot().floorPlan, floorSnapshotWithoutDesignLine());
    await loadFloor();
    expect(consoleError).toHaveBeenCalledExactlyOnceWith(
      "Loading the floor plan and the floor snapshot, and laying out the floor, failed:",
      new Error(MISSING_LINE_MESSAGE),
    );
  });
});

describe("reloading the floor snapshot", (): void => {
  beforeEach(async (): Promise<void> => {
    const { floorPlan, floorSnapshot }: FloorPlanWithSnapshot = designFloorPlanAndSnapshot();
    backEndAnswers(floorPlan, floorSnapshot);
    await loadFloor();
    backEndAnswers(floorPlan, floorSnapshotWithoutDesignLine());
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
