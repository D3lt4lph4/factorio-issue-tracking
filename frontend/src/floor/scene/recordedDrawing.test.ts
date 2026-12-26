// Pins every number of the drawing: the display objects the scene builds, written as text, must equal the drawings recorded in fixtures/recordedDrawings/.
// A missing recording is written; after a wanted change of the drawing, run the tests once with RECORD_DRAWING=1 to record it again.
// The looks other than the floor at rest are recorded as what changes from the look before, so a recording shows only what it is about.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import type { ContainerChild } from "pixi.js";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Shipping } from "../../api/servedList/Shipping";
import { StationState } from "../../api/servedList/StationState";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import type { RecordedFloorName } from "../layout/fixtures/RecordedFloorName";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { FloorHitKind } from "../layout/FloorHitKind";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import type { Point, Size } from "../layout/geometry";
import type { FloorHit } from "../layout/hitTest";
import type { ParkedTankLayout, SiloLayout, SpillLayout, StationLayout, StorageLayout, WorkItemLayout } from "../layout/line/lineLayout";
import type { OreLayout } from "../layout/oreLayout";
import { arrivalTravels, type ReloadPlan, type Travel } from "../travel/travelPlan";
import { Defence } from "./Defence";
import { withEmptyStorages, withEveryStationIn, withLargeSpills, withOnlyLine, withTroubledStations, withWideCounts } from "./fixtures/changedFloors";
import { type SceneWithoutRenderer, sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { type WrittenDrawing, drawingChanges, writtenDrawing } from "./fixtures/writtenDrawing";
import type { FilteredWorkItem } from "../dimming";

const DESKTOP: Size = { width: 1280, height: 800 };
const PHONE: Size = { width: 390, height: 700 };
const DETAILED_PIXELS_PER_TILE: number = 40;
const HALF_BLENDED_PIXELS_PER_TILE: number = 21;
/** Short enough for a tracer, which flies for 70 ms, to be seen. */
const FIGHT_FRAME_MS: number = 20;
/** A failing test names this many of the lines that differ. */
const SHOWN_DIFFERENCE_COUNT: number = 10;
/** Around the first character that differs in a line; the lines of the tracks are tens of thousands of characters long. */
const SHOWN_CHARACTERS_BEFORE_DIFFERENCE: number = 100;
const SHOWN_CHARACTER_COUNT: number = 160;

const { threeFactories, sample }: Record<RecordedFloorName, FloorConfigurationWithSnapshot> = recordedFloors;

function layoutOf({ floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot): FloorLayout {
  return layoutFloor(floorConfiguration, floorSnapshot);
}

function planOf(travels: Travel[]): ReloadPlan {
  return { travels, appearingWorkItemIds: [], vanishingWorkItemIds: [] };
}

function shownDifference(drawnLine: string, recordedLine: string): string {
  let position: number = 0;
  while (position < drawnLine.length && drawnLine[position] === recordedLine[position]) {
    position += 1;
  }
  const start: number = Math.max(0, position - SHOWN_CHARACTERS_BEFORE_DIFFERENCE);
  const shown = (line: string): string => line.slice(start, start + SHOWN_CHARACTER_COUNT);
  return `drawn    ${shown(drawnLine)}\nrecorded ${shown(recordedLine)}`;
}

/** Compared line by line: a difference between two whole drawings would be too long to read. */
function expectAsRecorded(recordingName: string, paragraphs: Iterable<string>): void {
  const drawnText: string = `${[...paragraphs].join("\n")}\n`;
  const recordedFile: string = fileURLToPath(new URL(`./fixtures/recordedDrawings/${recordingName}.txt`, import.meta.url));
  if (process.env.RECORD_DRAWING === "1" || !existsSync(recordedFile)) {
    mkdirSync(dirname(recordedFile), { recursive: true });
    writeFileSync(recordedFile, drawnText);
  }
  const drawnLines: string[] = drawnText.split("\n");
  const recordedLines: string[] = readFileSync(recordedFile, "utf8").split("\n");
  const differences: string[] = drawnLines.flatMap((drawnLine: string, index: number): string[] => {
    const recordedLine: string = recordedLines[index] ?? "";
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
  const scene: SceneWithoutRenderer = await sceneWithoutRenderer({ viewSize, reducedMotion });
  scene.floorScene.show(floorLayout, planOf(travels));
  scene.tick(0);
  return scene;
}

function changesMadeBy(scene: SceneWithoutRenderer, change: () => void): string[] {
  const drawingBefore: WrittenDrawing = writtenDrawing(scene.stage);
  change();
  return drawingChanges(drawingBefore, writtenDrawing(scene.stage));
}

interface SelectableThing {
  floorHit: FloorHit;
  point: Point;
}

/** A corner of a view, with where the pointer is to bring the card of a work item there. */
interface CardPlacement {
  corner: string;
  viewSize: Size;
  pointerPoint: Point;
}

/** A tap beside a storage, and whether it reaches it. */
interface StorageTap {
  pointerType: string;
  pixelsPerTile: number;
  distance: number;
  reached: boolean;
}

/** A storage this many pixels from the edge of the view, and whether revealing it moves the view. */
interface StorageReveal {
  distance: number;
  moves: boolean;
}

/** A press that moves before it is let go, and how many taps it makes. */
interface MovingPress {
  distance: number;
  tapCount: number;
}

/** One hit of every kind of thing that can be selected, with a point of the floor (in tiles) where it is. */
function selectableThings(floorLayout: FloorLayout): Record<string, SelectableThing> {
  const station: StationLayout = floorLayout.stations[0]!;
  const workItemLayout: WorkItemLayout = floorLayout.workItems[0]!;
  const storageLayout: StorageLayout = floorLayout.storages[0]!;
  const rocketSilo: SiloLayout = floorLayout.silos.find((silo: SiloLayout): boolean => silo.vehicle === Shipping.Rocket)!;
  const trainPlatform: SiloLayout = floorLayout.silos.find((silo: SiloLayout): boolean => silo.vehicle === Shipping.Train)!;
  const spill: SpillLayout = floorLayout.spills[0]!;
  const parkedTank: ParkedTankLayout = floorLayout.parkedTanks[0]!;
  const ore: OreLayout = floorLayout.ores[0]!;
  const middleOf = ({ rect }: { rect: { x: number; y: number; w: number; h: number } }): Point => ({ x: rect.x + rect.w / 2, y: rect.y + rect.h / 2 });
  return {
    station: { floorHit: { kind: FloorHitKind.Station, lineKey: station.lineKey, stepLabel: station.step.label, workItemId: null }, point: { x: station.rect.x + 0.5, y: station.rect.y + 0.25 } },
    workItem: { floorHit: { kind: FloorHitKind.Station, lineKey: workItemLayout.lineKey, stepLabel: workItemLayout.stepLabel, workItemId: workItemLayout.workItem.work_item_id }, point: workItemLayout.centre },
    storage: { floorHit: { kind: FloorHitKind.Storage, lineKey: storageLayout.lineKey }, point: middleOf(storageLayout) },
    rocketSilo: { floorHit: { kind: FloorHitKind.Silo, lineKey: rocketSilo.lineKey }, point: middleOf(rocketSilo) },
    trainPlatform: { floorHit: { kind: FloorHitKind.Silo, lineKey: trainPlatform.lineKey }, point: middleOf(trainPlatform) },
    spill: { floorHit: { kind: FloorHitKind.Spill, lineKey: spill.lineKey }, point: middleOf(spill) },
    parkedTank: { floorHit: { kind: FloorHitKind.Parked, lineKey: parkedTank.lineKey, label: parkedTank.label }, point: middleOf(parkedTank) },
    orePatch: { floorHit: { kind: FloorHitKind.Ore, name: ore.patch.name }, point: middleOf(ore) },
  };
}

const threeFactoriesLayout: FloorLayout = layoutOf(threeFactories);

function hover(scene: SceneWithoutRenderer, { x, y }: Point): void {
  scene.dispatch("pointermove", { pointerId: 1, pointerType: "mouse", clientX: x, clientY: y });
}

/** Numbers between 0 and 1 that are the same in every run, in place of `Math.random`. */
function repeatableRandom(): () => number {
  let state: number = 1;
  return (): number => {
    state = (state * 16807) % 2147483647;
    return state / 2147483647;
  };
}

afterEach((): void => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("the drawn floor against its recorded drawings", (): void => {
  it.each(Object.entries(recordedFloors))("draws the floor %s at rest as recorded", async (floorName: string, floor: FloorConfigurationWithSnapshot): Promise<void> => {
    const { stage }: SceneWithoutRenderer = await openedScene(layoutOf(floor));
    expectAsRecorded(`floorAtRest/${floorName}`, writtenDrawing(stage).values());
  });

  it("paints the textures of the belts, the work items and the floor plates as recorded", async (): Promise<void> => {
    const { writtenTextures }: SceneWithoutRenderer = await openedScene(layoutOf(sample));
    expectAsRecorded("textures", writtenTextures);
  });

  it.each<StationState>([StationState.Running, StationState.Bottleneck, StationState.Blocked, StationState.Starved, StationState.Idle])("draws every station in the state %s as recorded", async (stationState: StationState): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const changes: string[] = changesMadeBy(scene, (): void => scene.floorScene.show(layoutOf(withEveryStationIn(stationState, threeFactories)), planOf([])));
    expectAsRecorded(`stationState/${stationState}`, changes);
  });

  it("draws stations with wide names, late work items and warnings as recorded", async (): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const changes: string[] = changesMadeBy(scene, (): void => scene.floorScene.show(layoutOf(withTroubledStations(threeFactories)), planOf([])));
    expectAsRecorded("troubledStations", changes);
  });

  it("draws the same floor shown a second time as it was", async (): Promise<void> => {
    const floorLayout: FloorLayout = layoutOf(withTroubledStations(threeFactories));
    const scene: SceneWithoutRenderer = await openedScene(floorLayout);
    expect(changesMadeBy(scene, (): void => scene.floorScene.show(floorLayout, planOf([])))).toEqual([]);
  });

  it("draws spills of more work items than they have room for as recorded", async (): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const changes: string[] = changesMadeBy(scene, (): void => scene.floorScene.show(layoutOf(withLargeSpills(threeFactories)), planOf([])));
    expectAsRecorded("largeSpills", changes);
  });

  it("shrinks the counts wider than their room as recorded", async (): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const changes: string[] = changesMadeBy(scene, (): void => scene.floorScene.show(layoutOf(withWideCounts(threeFactories)), planOf([])));
    expectAsRecorded("wideCounts", changes);
  });

  it.each(Object.entries(selectableThings(threeFactoriesLayout)))("marks a selected %s as recorded", async (thingName: string, { floorHit }: SelectableThing): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const changes: string[] = changesMadeBy(scene, (): void => scene.floorScene.setSelection(floorHit));
    expectAsRecorded(`selected/${thingName}`, changes);
  });

  it.each(Object.entries(selectableThings(threeFactoriesLayout)))("marks a %s under the pointer as recorded", async (thingName: string, { point }: SelectableThing): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    scene.floorScene.lookAt(point.x, point.y, DETAILED_PIXELS_PER_TILE);
    scene.tick(0);
    const changes: string[] = changesMadeBy(scene, (): void => {
      hover(scene, { x: DESKTOP.width / 2, y: DESKTOP.height / 2 });
      scene.tick(0);
    });
    expectAsRecorded(`underPointer/${thingName}`, changes);
  });

  it.each([
    { corner: "bottomRight", viewSize: DESKTOP, pointerPoint: { x: 1270, y: 790 } },
    { corner: "leftOfNarrowView", viewSize: { width: 200, height: 700 }, pointerPoint: { x: 100, y: 300 } },
  ])("keeps the card of a work item inside the view at the $corner as recorded", async ({ corner, viewSize, pointerPoint }: CardPlacement): Promise<void> => {
    const floorLayout: FloorLayout = layoutOf(withTroubledStations(threeFactories));
    const { centre }: WorkItemLayout = floorLayout.workItems[0]!;
    const scene: SceneWithoutRenderer = await openedScene(floorLayout, { viewSize });
    const tilesFromPointer: Point = { x: (viewSize.width / 2 - pointerPoint.x) / DETAILED_PIXELS_PER_TILE, y: (viewSize.height / 2 - pointerPoint.y) / DETAILED_PIXELS_PER_TILE };
    scene.floorScene.lookAt(centre.x + tilesFromPointer.x, centre.y + tilesFromPointer.y, DETAILED_PIXELS_PER_TILE);
    scene.tick(0);
    expectAsRecorded(`cardOfWorkItem/${corner}`, changesMadeBy(scene, (): void => hover(scene, pointerPoint)));
  });

  it("shows the matching counts and dims the other work items under a filter as recorded", async (): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const isDimmed = (workItem: object): boolean => "iid" in workItem && Number(workItem.iid) % 2 === 1;
    const LOADED_MATCHING_COUNT: number = 1;
    const changes: string[] = changesMadeBy(scene, (): void =>
      scene.floorScene.setDimming(
        isDimmed,
        (workItems: FilteredWorkItem[]): number => workItems.filter((workItem: FilteredWorkItem): boolean => !isDimmed(workItem)).length,
        (): number => LOADED_MATCHING_COUNT,
      ),
    );
    expectAsRecorded("filtered", changes);
  });

  it.each(["support", "contracts"])("shows on the only silo, of the line %s, what a feature released as recorded", async (lineKey: string): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(layoutOf(withOnlyLine(lineKey, threeFactories)));
    const FEATURE_RELEASED_WORK_ITEM_COUNT: number = 7;
    const changes: string[] = changesMadeBy(scene, (): void => scene.floorScene.setReleasedWorkItemCount(FEATURE_RELEASED_WORK_ITEM_COUNT));
    expectAsRecorded(`releasedOfFeature/${lineKey}`, changes);
  });

  // The floor of three factories opens simplified: that level is recorded with the floor at rest.
  it.each([
    ["halfBlended", HALF_BLENDED_PIXELS_PER_TILE],
    ["detailed", DETAILED_PIXELS_PER_TILE],
  ])("draws the detail level %s as recorded", async (levelName: string, pixelsPerTile: number): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const changes: string[] = changesMadeBy(scene, (): void => {
      scene.floorScene.lookAt(0, 0, pixelsPerTile);
      scene.tick(0);
    });
    expectAsRecorded(`detailLevel/${levelName}`, changes);
  });
});

describe("the moving floor against its recorded drawings", (): void => {
  // The times fall in every stage of a train's round, and of the swing of one arm or another.
  it.each([0.6, 12, 22, 45, 60, 80, 95])("draws the floor %s seconds into its motion as recorded", async (seconds: number): Promise<void> => {
    vi.spyOn(Math, "random").mockImplementation(repeatableRandom());
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    const changes: string[] = changesMadeBy(scene, (): void => scene.tick(seconds * 1000));
    expectAsRecorded(`moving/after${seconds}Seconds`, changes);
  });

  it("draws the turning mergers of the sample floor 12 seconds into its motion as recorded", async (): Promise<void> => {
    vi.spyOn(Math, "random").mockImplementation(repeatableRandom());
    const scene: SceneWithoutRenderer = await openedScene(layoutOf(sample), { reducedMotion: false });
    expectAsRecorded("moving/sampleAfter12Seconds", changesMadeBy(scene, (): void => scene.tick(12000)));
  });

  it.each([2, 5, 10])("draws the turrets and biters %s seconds into their fights as recorded", async (seconds: number): Promise<void> => {
    vi.spyOn(Math, "random").mockImplementation(repeatableRandom());
    const defence: Defence = new Defence(layoutOf(sample));
    for (let elapsedMs: number = 0; elapsedMs < seconds * 1000; elapsedMs += FIGHT_FRAME_MS) {
      defence.advance(FIGHT_FRAME_MS);
    }
    expectAsRecorded(`fights/after${seconds}Seconds`, writtenDrawing(defence).values());
  });

  it("draws a storage draining to its new level as recorded", async (): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    scene.floorScene.show(layoutOf(withEmptyStorages(threeFactories)), planOf([]));
    const PART_OF_THE_DRAINING_MS: number = 500;
    const changes: string[] = changesMadeBy(scene, (): void => scene.tick(PART_OF_THE_DRAINING_MS));
    expectAsRecorded("drainingStorages", changes);
  });

  it("puts everything at rest as recorded when motion is turned off", async (): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    const WELL_INTO_THE_MOTION_MS: number = 22000;
    scene.tick(WELL_INTO_THE_MOTION_MS);
    const changes: string[] = changesMadeBy(scene, (): void => scene.setReducedMotion(true));
    expectAsRecorded("motionTurnedOff", changes);
  });

  it.each([100, 300, 500])("draws the work items %s ms into their arrival as recorded", async (elapsedMs: number): Promise<void> => {
    const floorLayout: FloorLayout = layoutOf(sample);
    const scene: SceneWithoutRenderer = await openedScene(floorLayout, { reducedMotion: false, travels: arrivalTravels(floorLayout) });
    const changes: string[] = changesMadeBy(scene, (): void => scene.tick(elapsedMs));
    expectAsRecorded(`arriving/after${elapsedMs}Ms`, changes);
  });

  it.each([400, 950, 1000])("draws a work item %s ms into leaving the floor in a second as recorded", async (elapsedMs: number): Promise<void> => {
    const floorLayout: FloorLayout = layoutOf(sample);
    const scene: SceneWithoutRenderer = await openedScene(floorLayout, { reducedMotion: false });
    const { workItem, centre }: WorkItemLayout = floorLayout.workItems[0]!;
    const chestPoint: Point = { x: centre.x + 5, y: centre.y + 2 };
    const travel: Travel = { workItemId: workItem.work_item_id, pathPoints: [centre, chestPoint], delayMs: 0, durationMs: 1000, leaves: true };
    const layoutWithoutWorkItem: FloorLayout = { ...floorLayout, workItems: floorLayout.workItems.slice(1) };
    const changes: string[] = changesMadeBy(scene, (): void => {
      scene.floorScene.show(layoutWithoutWorkItem, planOf([travel]));
      scene.tick(elapsedMs);
    });
    expectAsRecorded(`leaving/after${elapsedMs}Ms`, changes);
  });
});

describe("the view onto the floor against its recorded places", (): void => {
  const press = (scene: SceneWithoutRenderer, pointerId: number, x: number, y: number): void => scene.dispatch("pointerdown", { pointerId, pointerType: "touch", clientX: x, clientY: y });
  const drag = (scene: SceneWithoutRenderer, pointerId: number, x: number, y: number): void => scene.dispatch("pointermove", { pointerId, pointerType: "touch", clientX: x, clientY: y });
  const wheel = (scene: SceneWithoutRenderer, deltaY: number, deltaMode: number = 0): void => scene.dispatch("wheel", { deltaY, deltaMode, clientX: 300, clientY: 200 });
  const offscreenSilo: SiloLayout = threeFactoriesLayout.silos.at(-1)!;

  const viewMoves: Record<string, (scene: SceneWithoutRenderer) => void> = {
    opened: (): void => {},
    wheelTurned: (scene: SceneWithoutRenderer): void => wheel(scene, -200),
    wheelTurnedByLines: (scene: SceneWithoutRenderer): void => wheel(scene, -5, 1),
    zoomedInAsFarAsAllowed: (scene: SceneWithoutRenderer): void => wheel(scene, -100000),
    zoomedOutAsFarAsAllowed: (scene: SceneWithoutRenderer): void => wheel(scene, 100000),
    dragged: (scene: SceneWithoutRenderer): void => {
      press(scene, 1, 100, 100);
      drag(scene, 1, 150, 130);
    },
    pinched: (scene: SceneWithoutRenderer): void => {
      press(scene, 1, 100, 100);
      press(scene, 2, 200, 100);
      drag(scene, 2, 260, 140);
    },
    glidingToWholeFloor: (scene: SceneWithoutRenderer): void => {
      scene.floorScene.glideViewToWholeFloor();
      scene.tick(300);
    },
    slowingDownBeforeWholeFloor: (scene: SceneWithoutRenderer): void => {
      scene.floorScene.glideViewToWholeFloor();
      scene.tick(600);
    },
    arrivedAtWholeFloor: (scene: SceneWithoutRenderer): void => {
      scene.floorScene.glideViewToWholeFloor();
      scene.tick(800);
    },
    arrivedAtColumnsDown: (scene: SceneWithoutRenderer): void => {
      scene.floorScene.glideViewToWholeFactory("From us");
      scene.tick(800);
    },
    siloRevealed: (scene: SceneWithoutRenderer): void => scene.floorScene.reveal({ kind: FloorHitKind.Silo, lineKey: offscreenSilo.lineKey }),
    fittedViewResized: (scene: SceneWithoutRenderer): void => scene.resize({ width: 900, height: 600 }),
    draggedViewResized: (scene: SceneWithoutRenderer): void => {
      wheel(scene, -200);
      scene.resize({ width: 900, height: 600 });
    },
  };

  function expectViewAsRecorded(recordingName: string, { stage }: SceneWithoutRenderer): void {
    const world: ContainerChild = stage.children[0]!;
    expectAsRecorded(`view/${recordingName}`, [writtenDrawing(world).get("0")!]);
  }

  it.each(Object.entries(viewMoves))("shows the floor where recorded once %s", async (moveName: string, move: (scene: SceneWithoutRenderer) => void): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout, { reducedMotion: false });
    move(scene);
    expectViewAsRecorded(moveName, scene);
  });

  it("opens on a phone where recorded", async (): Promise<void> => {
    expectViewAsRecorded("openedOnPhone", await openedScene(threeFactoriesLayout, { viewSize: PHONE }));
  });

  it("opens a floor of one factory with the ground around it where recorded", async (): Promise<void> => {
    expectViewAsRecorded("openedOnOneFactory", await openedScene(layoutOf(sample)));
  });

  it("tells where stations and storages are on screen as recorded", async (): Promise<void> => {
    const { floorScene }: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const { stations, storages }: FloorLayout = threeFactoriesLayout;
    const centres: (string | Point | null)[][] = [
      ...stations.map(({ lineKey, step }: StationLayout): (string | Point | null)[] => [lineKey, step.label, floorScene.stationScreenCentre(lineKey, step.label)]),
      ...storages.map(({ lineKey }: StorageLayout): (string | Point | null)[] => [lineKey, "storage", floorScene.storageScreenCentre(lineKey)]),
    ];
    const withoutFloatNoise = (_key: string, value: unknown): unknown => (typeof value === "number" ? Number(value.toFixed(6)) : value);
    expectAsRecorded("view/centresOnScreen", centres.map((centre: (string | Point | null)[]): string => JSON.stringify(centre, withoutFloatNoise)));
  });

  /** The storage the taps aim at, its left edge in the middle of the view. */
  const storageLayout: StorageLayout = threeFactoriesLayout.storages[0]!;
  async function sceneAtStorageEdge(pixelsPerTile: number): Promise<SceneWithoutRenderer> {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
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
  ])("a $pointerType tap $distance pixels beside a storage at $pixelsPerTile pixels per tile reaches it: $reached", async ({ pointerType, pixelsPerTile, distance, reached }: StorageTap): Promise<void> => {
    const scene: SceneWithoutRenderer = await sceneAtStorageEdge(pixelsPerTile);
    const pointer: Record<string, string | number> = { pointerId: 1, pointerType, clientX: DESKTOP.width / 2 - distance, clientY: DESKTOP.height / 2 };
    scene.dispatch("pointerdown", pointer);
    scene.dispatch("pointerup", pointer);
    expect(scene.reportedHits.map((floorHit: FloorHit | null): boolean => floorHit?.kind === FloorHitKind.Storage)).toEqual([reached]);
  });

  it.each([
    { distance: 24.1, moves: false },
    { distance: 23.9, moves: true },
  ])("revealing a storage $distance pixels from the edge of the view moves the view: $moves", async ({ distance, moves }: StorageReveal): Promise<void> => {
    const { floorScene, stage }: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const pixelsPerTile: number = DETAILED_PIXELS_PER_TILE;
    floorScene.lookAt(storageLayout.rect.x + (DESKTOP.width / 2 - distance) / pixelsPerTile, storageLayout.rect.y, pixelsPerTile);
    const world: ContainerChild = stage.children[0]!;
    const leftBefore: number = world.x;
    floorScene.reveal({ kind: FloorHitKind.Storage, lineKey: storageLayout.lineKey });
    expect(world.x !== leftBefore).toBe(moves);
  });

  it("a tap on a work item of the detailed floor selects it", async (): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    const { workItem, centre }: WorkItemLayout = threeFactoriesLayout.workItems[0]!;
    scene.floorScene.lookAt(centre.x, centre.y, DETAILED_PIXELS_PER_TILE);
    scene.tick(0);
    press(scene, 1, DESKTOP.width / 2, DESKTOP.height / 2);
    scene.dispatch("pointerup", { pointerId: 1, pointerType: "touch", clientX: DESKTOP.width / 2, clientY: DESKTOP.height / 2 });
    expect(scene.reportedHits).toMatchObject([{ kind: FloorHitKind.Station, workItemId: workItem.work_item_id }]);
  });

  it.each([
    { distance: 7.9, tapCount: 1 },
    { distance: 8.1, tapCount: 0 },
  ])("a press that moves $distance pixels makes $tapCount taps", async ({ distance, tapCount }: MovingPress): Promise<void> => {
    const scene: SceneWithoutRenderer = await openedScene(threeFactoriesLayout);
    press(scene, 1, 100, 100);
    drag(scene, 1, 100 + distance, 100);
    scene.dispatch("pointerup", { pointerId: 1, pointerType: "touch", clientX: 100 + distance, clientY: 100 });
    expect(scene.reportedHits.length).toBe(tapCount);
  });
});
