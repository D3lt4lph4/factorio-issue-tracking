// The whole floor in the view, under the "Go to" buttons that lie over its top.
import type { ContainerChild } from "pixi.js";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { RecordedFloorName } from "../layout/fixtures/RecordedFloorName";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import type { Rect, Size } from "../layout/geometry";
import { type SceneWithoutRenderer, sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { TILE } from "./floorPalette";

const DESKTOP: Size = { width: 1280, height: 800 };
const COVERED_TOP_HEIGHT: number = 50;
/** Longer than any glide of the view. */
const GLIDE_END_MS: number = 2000;

afterEach((): void => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

interface GroundOnScreen {
  topY: number;
  bottomY: number;
}

/** Where the ground of a floor starts and ends on screen, from top to bottom, once the view shows the whole floor. */
async function groundOnScreen(floorName: RecordedFloorName, coveredTopHeight: number): Promise<GroundOnScreen> {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[floorName];
  const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
  const { floorScene, stage, tick }: SceneWithoutRenderer = await sceneWithoutRenderer({ viewSize: DESKTOP, reducedMotion: true, coveredTopHeight });
  floorScene.show(floorLayout, { travels: [], appearingWorkItemIds: [], vanishingWorkItemIds: [] });
  floorScene.glideViewToWholeFloor();
  tick(GLIDE_END_MS);
  const world: ContainerChild = stage.children[0]!;
  const { y, h }: Rect = floorLayout.bounds;
  return { topY: y * TILE * world.scale.y + world.y, bottomY: (y + h) * TILE * world.scale.y + world.y };
}

describe("the view of the whole floor", (): void => {
  it("keeps the top track below the buttons", async (): Promise<void> => {
    const { topY }: GroundOnScreen = await groundOnScreen(RecordedFloorName.ThreeFactories, COVERED_TOP_HEIGHT);
    expect(topY).toBeGreaterThan(COVERED_TOP_HEIGHT);
  });

  it("still ends inside the view with the buttons over its top", async (): Promise<void> => {
    const { bottomY }: GroundOnScreen = await groundOnScreen(RecordedFloorName.ThreeFactories, COVERED_TOP_HEIGHT);
    expect(bottomY).toBeLessThan(DESKTOP.height);
  });

  it("stays the same on a floor of one factory, which has no track", async (): Promise<void> => {
    expect(await groundOnScreen(RecordedFloorName.Sample, COVERED_TOP_HEIGHT)).toEqual(await groundOnScreen(RecordedFloorName.Sample, 0));
  });
});
