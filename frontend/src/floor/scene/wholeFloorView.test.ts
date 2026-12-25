// The whole floor in the view, under the "Go to" buttons that lie over its top.
import { afterEach, describe, expect, it, vi } from "vitest";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { layoutFloor } from "../layout/floorLayout";
import { sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { TILE } from "./floorPalette";

const DESKTOP = { width: 1280, height: 800 };
const COVERED_TOP_HEIGHT = 50;
/** Longer than any glide of the view. */
const GLIDE_END_MS = 2000;

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

/** Where the ground of a floor starts and ends on screen, from top to bottom, once the view shows the whole floor. */
async function groundOnScreen(floorName: "threeFactories" | "sample", coveredTopHeight: number): Promise<{ topY: number; bottomY: number }> {
  const { floorConfiguration, floorSnapshot } = recordedFloors[floorName];
  const floorLayout = layoutFloor(floorConfiguration, floorSnapshot);
  const { floorScene, stage, tick } = await sceneWithoutRenderer({ viewSize: DESKTOP, reducedMotion: true, coveredTopHeight });
  floorScene.show(floorLayout, { travels: [], appear: [], vanish: [] });
  floorScene.glideViewToWholeFloor();
  tick(GLIDE_END_MS);
  const world = stage.children[0]!;
  const { y, h } = floorLayout.bounds;
  return { topY: y * TILE * world.scale.y + world.y, bottomY: (y + h) * TILE * world.scale.y + world.y };
}

describe("the view of the whole floor", () => {
  it("keeps the top track below the buttons", async () => {
    const { topY } = await groundOnScreen("threeFactories", COVERED_TOP_HEIGHT);
    expect(topY).toBeGreaterThan(COVERED_TOP_HEIGHT);
  });

  it("still ends inside the view with the buttons over its top", async () => {
    const { bottomY } = await groundOnScreen("threeFactories", COVERED_TOP_HEIGHT);
    expect(bottomY).toBeLessThan(DESKTOP.height);
  });

  it("stays the same on a floor of one factory, which has no track", async () => {
    expect(await groundOnScreen("sample", COVERED_TOP_HEIGHT)).toEqual(await groundOnScreen("sample", 0));
  });
});
