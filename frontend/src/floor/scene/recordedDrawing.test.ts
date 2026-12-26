// Pins every number of the drawing: the display objects the scene builds, written as text, must equal the drawings recorded in fixtures/recordedDrawings/.
// A missing recording is written; after a wanted change of the drawing, run the tests once with RECORD_DRAWING=1 to record it again.
// The looks other than the floor at rest are recorded as what changes from the look before, so a recording shows only what it is about.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { StationState } from "../../api/generated/StationState";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import type { Point, Size } from "../layout/geometry";
import type { FloorHit } from "../layout/hitTest";
import { arrivalTravels, type ReloadPlan, type Travel } from "../travel/travelPlan";
import { Defence } from "./Defence";
import { withEmptyStorages, withEveryStationIn, withLargeSpills, withOnlyLine, withTroubledStations, withWideCounts } from "./fixtures/changedFloors";
import { type SceneWithoutRenderer, sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { drawingChanges, writtenDrawing } from "./fixtures/writtenDrawing";

const DESKTOP: Size = { width: 1280, height: 800 };
const PHONE: Size = { width: 390, height: 700 };
const DETAILED_PIXELS_PER_TILE = 40;
const HALF_BLENDED_PIXELS_PER_TILE = 21;
/** Short enough for a tracer, which flies for 70 ms, to be seen. */
const FIGHT_FRAME_MS = 20;
/** A failing test names this many of the lines that differ. */
const SHOWN_DIFFERENCE_COUNT = 10;
/** Around the first character that differs in a line; the lines of the tracks are tens of thousands of characters long. */
const SHOWN_CHARACTERS_BEFORE_DIFFERENCE = 100;
const SHOWN_CHARACTER_COUNT = 160;

const { threeFactories, sample } = recordedFloors;

function layoutOf({ floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot): FloorLayout {
  return layoutFloor(floorConfiguration, floorSnapshot);
}

function planOf(travels: Travel[]): ReloadPlan {
  return { travels, appear: [], vanish: [] };
}

function shownDifference(drawnLine: string, recordedLine: string): string {
  let position = 0;
  while (position < drawnLine.length && drawnLine[position] === recordedLine[position]) {
    position += 1;
  }
  const start = Math.max(0, position - SHOWN_CHARACTERS_BEFORE_DIFFERENCE);
  const shown = (line: string) => line.slice(start, start + SHOWN_CHARACTER_COUNT);
  return `drawn    ${shown(drawnLine)}\nrecorded ${shown(recordedLine)}`;
}

/** Compared line by line: a difference between two whole drawings would be too long to read. */
function expectAsRecorded(recordingName: string, paragraphs: Iterable<string>): void {
  const drawnText = `${[...paragraphs].join("\n")}\n`;
  const recordedFile = fileURLToPath(new URL(`./fixtures/recordedDrawings/${recordingName}.txt`, import.meta.url));
  if (process.env.RECORD_DRAWING === "1" || !existsSync(recordedFile)) {
    mkdirSync(dirname(recordedFile), { recursive: true });
    writeFileSync(recordedFile, drawnText);
  }
  const drawnLines = drawnText.split("\n");
  const recordedLines = readFileSync(recordedFile, "utf8").split("\n");
  const differences = drawnLines.flatMap((drawnLine, index) => {
    const recordedLine = recordedLines[index] ?? "";
    return drawnLine === recordedLine ? [] : [`line ${index + 1}\n${shownDifference(drawnLine, recordedLine)}`];
  });
  expect(differences.slice(0, SHOWN_DIFFERENCE_COUNT)).toEqual([]);
  expect(drawnLines.length).toBe(recordedLines.length);
}

/** The floor as it opens, one frame in. */
async function openedScene(
  floorLayout: FloorLayout,
  { viewSize = DESKTOP, reducedMotion = true, travels = [] }: { viewSize?: Size; reducedMotion?: boolean; travels?: Travel[] } = {},
): Promise<SceneWithoutRenderer> {
  const scene = await sceneWithoutRenderer({ viewSize, reducedMotion });
  scene.floorScene.show(floorLayout, planOf(travels));
  scene.tick(0);
  return scene;
}

function changesMadeBy(scene: SceneWithoutRenderer, change: () => void): string[] {
  const drawingBefore = writtenDrawing(scene.stage);
  change();
  return drawingChanges(drawingBefore, writtenDrawing(scene.stage));
}

/** One hit of every kind of thing that can be selected, with a point of the floor (in tiles) where it is. */
function selectableThings(floorLayout: FloorLayout): Record<string, { floorHit: FloorHit; point: Point }> {
  const station = floorLayout.stations[0]!;
  const workItemLayout = floorLayout.workItems[0]!;
  const storage = floorLayout.storages[0]!;
  const rocketSilo = floorLayout.silos.find((silo) => silo.vehicle === "rocket")!;
  const trainPlatform = floorLayout.silos.find((silo) => silo.vehicle === "train")!;
  const spill = floorLayout.spills[0]!;
  const parkedTank = floorLayout.parkedTanks[0]!;
  const ore = floorLayout.ores[0]!;
  const middleOf = ({ rect }: { rect: { x: number; y: number; w: number; h: number } }) => ({ x: rect.x + rect.w / 2, y: rect.y + rect.h / 2 });
  return {
    station: { floorHit: { kind: "station", lineKey: station.lineKey, stepLabel: station.step.label, workItemId: null }, point: { x: station.rect.x + 0.5, y: station.rect.y + 0.25 } },
    workItem: { floorHit: { kind: "station", lineKey: workItemLayout.lineKey, stepLabel: workItemLayout.stepLabel, workItemId: workItemLayout.workItem.work_item_id }, point: workItemLayout.centre },
    storage: { floorHit: { kind: "storage", lineKey: storage.lineKey }, point: middleOf(storage) },
    rocketSilo: { floorHit: { kind: "silo", lineKey: rocketSilo.lineKey }, point: middleOf(rocketSilo) },
    trainPlatform: { floorHit: { kind: "silo", lineKey: trainPlatform.lineKey }, point: middleOf(trainPlatform) },
    spill: { floorHit: { kind: "spill", lineKey: spill.lineKey }, point: middleOf(spill) },
    parkedTank: { floorHit: { kind: "parked", lineKey: parkedTank.lineKey, label: parkedTank.label }, point: middleOf(parkedTank) },
    orePatch: { floorHit: { kind: "ore", name: ore.patch.name }, point: middleOf(ore) },
  };
}

const threeFactoriesLayout = layoutOf(threeFactories);

function hover(scene: SceneWithoutRenderer, { x, y }: Point): void {
  scene.dispatch("pointermove", { pointerId: 1, pointerType: "mouse", clientX: x, clientY: y });
}

/** Numbers between 0 and 1 that are the same in every run, in place of `Math.random`. */
function repeatableRandom(): () => number {
  let state = 1;
  return () => {
    state = (state * 16807) % 2147483647;
    return state / 2147483647;
  };
}

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("the drawn floor against its recorded drawings", () => {
  it.each(Object.entries(recordedFloors))("draws the floor %s at rest as recorded", async (floorName, floor) => {
    const { stage } = await openedScene(layoutOf(floor));
    expectAsRecorded(`floorAtRest/${floorName}`, writtenDrawing(stage).values());
  });

  it("paints the textures of the belts, the work items and the floor plates as recorded", async () => {
    const { writtenTextures } = await openedScene(layoutOf(sample));
    expectAsRecorded("textures", writtenTextures);
  });

  it.each<StationState>(["running", "bottleneck", "blocked", "starved", "idle"])("draws every station in the state %s as recorded", async (stationState) => {
    const scene = await openedScene(threeFactoriesLayout);
    const changes = changesMadeBy(scene, () => scene.floorScene.show(layoutOf(withEveryStationIn(stationState, threeFactories)), planOf([])));
    expectAsRecorded(`stationState/${stationState}`, changes);
  });

  it("draws stations with wide names, late work items and warnings as recorded", async () => {
    const scene = await openedScene(threeFactoriesLayout);
    const changes = changesMadeBy(scene, () => scene.floorScene.show(layoutOf(withTroubledStations(threeFactories)), planOf([])));
    expectAsRecorded("troubledStations", changes);
  });

  it("draws the same floor shown a second time as it was", async () => {
    const floorLayout = layoutOf(withTroubledStations(threeFactories));
    const scene = await openedScene(floorLayout);
    expect(changesMadeBy(scene, () => scene.floorScene.show(floorLayout, planOf([])))).toEqual([]);
  });

  it("draws spills of more work items than they have room for as recorded", async () => {
    const scene = await openedScene(threeFactoriesLayout);
    const changes = changesMadeBy(scene, () => scene.floorScene.show(layoutOf(withLargeSpills(threeFactories)), planOf([])));
    expectAsRecorded("largeSpills", changes);
  });

  it("shrinks the counts wider than their room as recorded", async () => {
    const scene = await openedScene(threeFactoriesLayout);
    const changes = changesMadeBy(scene, () => scene.floorScene.show(layoutOf(withWideCounts(threeFactories)), planOf([])));
    expectAsRecorded("wideCounts", changes);
  });

  it.each(Object.entries(selectableThings(threeFactoriesLayout)))("marks a selected %s as recorded", async (thingName, { floorHit }) => {
    const scene = await openedScene(threeFactoriesLayout);
    const changes = changesMadeBy(scene, () => scene.floorScene.setSelection(floorHit));
    expectAsRecorded(`selected/${thingName}`, changes);
  });

  it.each(Object.entries(selectableThings(threeFactoriesLayout)))("marks a %s under the pointer as recorded", async (thingName, { point }) => {
    const scene = await openedScene(threeFactoriesLayout);
    scene.floorScene.lookAt(point.x, point.y, DETAILED_PIXELS_PER_TILE);
    scene.tick(0);
    const changes = changesMadeBy(scene, () => {
      hover(scene, { x: DESKTOP.width / 2, y: DESKTOP.height / 2 });
      scene.tick(0);
    });
    expectAsRecorded(`underPointer/${thingName}`, changes);
  });

  it.each([
    { corner: "bottomRight", viewSize: DESKTOP, pointerPoint: { x: 1270, y: 790 } },
    { corner: "leftOfNarrowView", viewSize: { width: 200, height: 700 }, pointerPoint: { x: 100, y: 300 } },
  ])("keeps the card of a work item inside the view at the $corner as recorded", async ({ corner, viewSize, pointerPoint }) => {
    const floorLayout = layoutOf(withTroubledStations(threeFactories));
    const { centre } = floorLayout.workItems[0]!;
    const scene = await openedScene(floorLayout, { viewSize });
    const tilesFromPointer = { x: (viewSize.width / 2 - pointerPoint.x) / DETAILED_PIXELS_PER_TILE, y: (viewSize.height / 2 - pointerPoint.y) / DETAILED_PIXELS_PER_TILE };
    scene.floorScene.lookAt(centre.x + tilesFromPointer.x, centre.y + tilesFromPointer.y, DETAILED_PIXELS_PER_TILE);
    scene.tick(0);
    expectAsRecorded(`cardOfWorkItem/${corner}`, changesMadeBy(scene, () => hover(scene, pointerPoint)));
  });

  it("shows the matching counts and dims the other work items under a filter as recorded", async () => {
    const scene = await openedScene(threeFactoriesLayout);
    const isDimmed = (workItem: object) => "iid" in workItem && Number(workItem.iid) % 2 === 1;
    const changes = changesMadeBy(scene, () =>
      scene.floorScene.setDimming(
        isDimmed,
        (workItems) => workItems.filter((workItem) => !isDimmed(workItem)).length,
        () => 1,
      ),
    );
    expectAsRecorded("filtered", changes);
  });

  it.each(["support", "contracts"])("shows on the only silo, of the line %s, what a feature released as recorded", async (lineKey) => {
    const scene = await openedScene(layoutOf(withOnlyLine(lineKey, threeFactories)));
    const changes = changesMadeBy(scene, () => scene.floorScene.setReleasedCount(7));
    expectAsRecorded(`releasedOfFeature/${lineKey}`, changes);
  });

  // The floor of three factories opens simplified: that level is recorded with the floor at rest.
  it.each([
    ["halfBlended", HALF_BLENDED_PIXELS_PER_TILE],
    ["detailed", DETAILED_PIXELS_PER_TILE],
  ])("draws the detail level %s as recorded", async (levelName, pixelsPerTile) => {
    const scene = await openedScene(threeFactoriesLayout);
    const changes = changesMadeBy(scene, () => {
      scene.floorScene.lookAt(0, 0, pixelsPerTile);
      scene.tick(0);
    });
    expectAsRecorded(`detailLevel/${levelName}`, changes);
  });
});

describe("the moving floor against its recorded drawings", () => {
  // The times fall in every stage of a train's round, and of the swing of one arm or another.
  it.each([0.6, 12, 22, 45, 60, 80, 95])("draws the floor %s seconds into its motion as recorded", async (seconds) => {
    vi.spyOn(Math, "random").mockImplementation(repeatableRandom());
    const scene = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    const changes = changesMadeBy(scene, () => scene.tick(seconds * 1000));
    expectAsRecorded(`moving/after${seconds}Seconds`, changes);
  });

  it("draws the turning mergers of the sample floor 12 seconds into its motion as recorded", async () => {
    vi.spyOn(Math, "random").mockImplementation(repeatableRandom());
    const scene = await openedScene(layoutOf(sample), { reducedMotion: false });
    expectAsRecorded("moving/sampleAfter12Seconds", changesMadeBy(scene, () => scene.tick(12000)));
  });

  it.each([2, 5, 10])("draws the turrets and biters %s seconds into their fights as recorded", async (seconds) => {
    vi.spyOn(Math, "random").mockImplementation(repeatableRandom());
    const defence = new Defence(layoutOf(sample));
    for (let elapsedMs = 0; elapsedMs < seconds * 1000; elapsedMs += FIGHT_FRAME_MS) {
      defence.advance(FIGHT_FRAME_MS);
    }
    expectAsRecorded(`fights/after${seconds}Seconds`, writtenDrawing(defence).values());
  });

  it("draws a storage draining to its new level as recorded", async () => {
    const scene = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    scene.floorScene.show(layoutOf(withEmptyStorages(threeFactories)), planOf([]));
    const changes = changesMadeBy(scene, () => scene.tick(500));
    expectAsRecorded("drainingStorages", changes);
  });

  it("puts everything at rest as recorded when motion is turned off", async () => {
    const scene = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    scene.tick(22000);
    const changes = changesMadeBy(scene, () => scene.setReducedMotion(true));
    expectAsRecorded("motionTurnedOff", changes);
  });

  it.each([100, 300, 500])("draws the work items %s ms into their arrival as recorded", async (elapsedMs) => {
    const floorLayout = layoutOf(sample);
    const scene = await openedScene(floorLayout, { reducedMotion: false, travels: arrivalTravels(floorLayout) });
    const changes = changesMadeBy(scene, () => scene.tick(elapsedMs));
    expectAsRecorded(`arriving/after${elapsedMs}Ms`, changes);
  });

  it.each([400, 950, 1000])("draws a work item %s ms into leaving the floor in a second as recorded", async (elapsedMs) => {
    const floorLayout = layoutOf(sample);
    const scene = await openedScene(floorLayout, { reducedMotion: false });
    const { workItem, centre } = floorLayout.workItems[0]!;
    const chestPoint = { x: centre.x + 5, y: centre.y + 2 };
    const travel: Travel = { workItemId: workItem.work_item_id, pathPoints: [centre, chestPoint], delayMs: 0, durationMs: 1000, leaves: true };
    const layoutWithoutWorkItem = { ...floorLayout, workItems: floorLayout.workItems.slice(1) };
    const changes = changesMadeBy(scene, () => {
      scene.floorScene.show(layoutWithoutWorkItem, planOf([travel]));
      scene.tick(elapsedMs);
    });
    expectAsRecorded(`leaving/after${elapsedMs}Ms`, changes);
  });
});

describe("the view onto the floor against its recorded places", () => {
  const press = (scene: SceneWithoutRenderer, pointerId: number, x: number, y: number) => scene.dispatch("pointerdown", { pointerId, pointerType: "touch", clientX: x, clientY: y });
  const drag = (scene: SceneWithoutRenderer, pointerId: number, x: number, y: number) => scene.dispatch("pointermove", { pointerId, pointerType: "touch", clientX: x, clientY: y });
  const wheel = (scene: SceneWithoutRenderer, deltaY: number, deltaMode = 0) => scene.dispatch("wheel", { deltaY, deltaMode, clientX: 300, clientY: 200 });
  const offscreenSilo = threeFactoriesLayout.silos.at(-1)!;

  const viewMoves: Record<string, (scene: SceneWithoutRenderer) => void> = {
    opened: () => {},
    wheelTurned: (scene) => wheel(scene, -200),
    wheelTurnedByLines: (scene) => wheel(scene, -5, 1),
    zoomedInAsFarAsAllowed: (scene) => wheel(scene, -100000),
    zoomedOutAsFarAsAllowed: (scene) => wheel(scene, 100000),
    dragged: (scene) => {
      press(scene, 1, 100, 100);
      drag(scene, 1, 150, 130);
    },
    pinched: (scene) => {
      press(scene, 1, 100, 100);
      press(scene, 2, 200, 100);
      drag(scene, 2, 260, 140);
    },
    glidingToWholeFloor: (scene) => {
      scene.floorScene.glideViewToWholeFloor();
      scene.tick(300);
    },
    slowingDownBeforeWholeFloor: (scene) => {
      scene.floorScene.glideViewToWholeFloor();
      scene.tick(600);
    },
    arrivedAtWholeFloor: (scene) => {
      scene.floorScene.glideViewToWholeFloor();
      scene.tick(800);
    },
    arrivedAtColumnsDown: (scene) => {
      scene.floorScene.glideViewToWholeFactory("From us");
      scene.tick(800);
    },
    siloRevealed: (scene) => scene.floorScene.reveal({ kind: "silo", lineKey: offscreenSilo.lineKey }),
    fittedViewResized: (scene) => scene.resize({ width: 900, height: 600 }),
    draggedViewResized: (scene) => {
      wheel(scene, -200);
      scene.resize({ width: 900, height: 600 });
    },
  };

  function expectViewAsRecorded(recordingName: string, { stage }: SceneWithoutRenderer): void {
    const world = stage.children[0]!;
    expectAsRecorded(`view/${recordingName}`, [writtenDrawing(world).get("0")!]);
  }

  it.each(Object.entries(viewMoves))("shows the floor where recorded once %s", async (moveName, move) => {
    const scene = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    move(scene);
    expectViewAsRecorded(moveName, scene);
  });

  it("opens on a phone where recorded", async () => {
    expectViewAsRecorded("openedOnPhone", await openedScene(threeFactoriesLayout, { viewSize: PHONE }));
  });

  it("opens a floor of one factory with the ground around it where recorded", async () => {
    expectViewAsRecorded("openedOnOneFactory", await openedScene(layoutOf(sample)));
  });

  it("tells where stations and storages are on screen as recorded", async () => {
    const { floorScene } = await openedScene(threeFactoriesLayout);
    const { stations, storages } = threeFactoriesLayout;
    const centres = [
      ...stations.map(({ lineKey, step }) => [lineKey, step.label, floorScene.stationScreenCentre(lineKey, step.label)]),
      ...storages.map(({ lineKey }) => [lineKey, "storage", floorScene.storageScreenCentre(lineKey)]),
    ];
    const withoutFloatNoise = (_key: string, value: unknown) => (typeof value === "number" ? Number(value.toFixed(6)) : value);
    expectAsRecorded("view/centresOnScreen", centres.map((centre) => JSON.stringify(centre, withoutFloatNoise)));
  });

  /** The storage the taps aim at, its left edge in the middle of the view. */
  const storageLayout = threeFactoriesLayout.storages[0]!;
  async function sceneAtStorageEdge(pixelsPerTile: number): Promise<SceneWithoutRenderer> {
    const scene = await openedScene(threeFactoriesLayout);
    scene.floorScene.lookAt(storageLayout.rect.x, storageLayout.rect.y + storageLayout.rect.h / 2, pixelsPerTile);
    scene.tick(0);
    return scene;
  }

  it.each([
    { pointerType: "mouse", pixelsPerTile: 40, distance: 3.9, reached: true },
    { pointerType: "mouse", pixelsPerTile: 40, distance: 4.1, reached: false },
    { pointerType: "touch", pixelsPerTile: 40, distance: 13.9, reached: true },
    { pointerType: "touch", pixelsPerTile: 40, distance: 14.1, reached: false },
    // Zoomed out, the reach is held at 0.6 tiles.
    { pointerType: "touch", pixelsPerTile: 10, distance: 5.9, reached: true },
    { pointerType: "touch", pixelsPerTile: 10, distance: 6.1, reached: false },
  ])("a $pointerType tap $distance pixels beside a storage at $pixelsPerTile pixels per tile reaches it: $reached", async ({ pointerType, pixelsPerTile, distance, reached }) => {
    const scene = await sceneAtStorageEdge(pixelsPerTile);
    const pointer = { pointerId: 1, pointerType, clientX: DESKTOP.width / 2 - distance, clientY: DESKTOP.height / 2 };
    scene.dispatch("pointerdown", pointer);
    scene.dispatch("pointerup", pointer);
    expect(scene.reportedHits.map((floorHit) => floorHit?.kind === "storage")).toEqual([reached]);
  });

  it.each([
    { distance: 24.1, moves: false },
    { distance: 23.9, moves: true },
  ])("revealing a storage $distance pixels from the edge of the view moves the view: $moves", async ({ distance, moves }) => {
    const { floorScene, stage } = await openedScene(threeFactoriesLayout);
    const pixelsPerTile = DETAILED_PIXELS_PER_TILE;
    floorScene.lookAt(storageLayout.rect.x + (DESKTOP.width / 2 - distance) / pixelsPerTile, storageLayout.rect.y, pixelsPerTile);
    const world = stage.children[0]!;
    const leftBefore = world.x;
    floorScene.reveal({ kind: "storage", lineKey: storageLayout.lineKey });
    expect(world.x !== leftBefore).toBe(moves);
  });

  it("a tap on a work item of the detailed floor selects it", async () => {
    const scene = await openedScene(threeFactoriesLayout);
    const { workItem, centre } = threeFactoriesLayout.workItems[0]!;
    scene.floorScene.lookAt(centre.x, centre.y, DETAILED_PIXELS_PER_TILE);
    scene.tick(0);
    press(scene, 1, DESKTOP.width / 2, DESKTOP.height / 2);
    scene.dispatch("pointerup", { pointerId: 1, pointerType: "touch", clientX: DESKTOP.width / 2, clientY: DESKTOP.height / 2 });
    expect(scene.reportedHits).toMatchObject([{ kind: "station", workItemId: workItem.work_item_id }]);
  });

  it.each([
    { distance: 7.9, tapCount: 1 },
    { distance: 8.1, tapCount: 0 },
  ])("a press that moves $distance pixels makes $tapCount taps", async ({ distance, tapCount }) => {
    const scene = await openedScene(threeFactoriesLayout);
    press(scene, 1, 100, 100);
    drag(scene, 1, 100 + distance, 100);
    scene.dispatch("pointerup", { pointerId: 1, pointerType: "touch", clientX: 100 + distance, clientY: 100 });
    expect(scene.reportedHits.length).toBe(tapCount);
  });
});
