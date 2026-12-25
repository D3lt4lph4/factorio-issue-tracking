// The name and the last launch of the rocket silos of columns as they are drawn, wrapped, measured against the tracks and what stands near them.
import { type Container, Text } from "pixi.js";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { groundOf } from "../layout/fixtures/trackSides";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import { overlaps, type Rect } from "../layout/geometry";
import { sidesOf } from "../layout/track/trackSide";
import { Chest } from "./Chest";
import { sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { writtenDrawing } from "./fixtures/writtenDrawing";
import { TILE } from "./floorPalette";
import { RocketSilo } from "./RocketSilo";

/** In pixels of the floor, whatever the view shows of it. */
function boundsOnFloor(displayObject: Container, world: Container): Rect {
  const { x, y, width, height } = displayObject.getBounds();
  return { x: (x - world.x) / world.scale.x, y: (y - world.y) / world.scale.y, w: width / world.scale.x, h: height / world.scale.y };
}

function inPixels({ x, y, w, h }: Rect): Rect {
  return { x: x * TILE, y: y * TILE, w: w * TILE, h: h * TILE };
}

function drawnWithin(displayObject: Container): Container[] {
  return [displayObject, ...displayObject.children.flatMap(drawnWithin)];
}

/** A silo of a column with the bounds of the texts written around it. */
interface RocketSiloTexts {
  rocketSilo: RocketSilo;
  nameRect: Rect;
  launchRect: Rect;
}

interface DrawnRocketColumns {
  rocketSiloTexts: RocketSiloTexts[];
  trackGroundRects: Rect[];
  /** The silos and platforms, their own silo included, the machines, the chests and the names of the exits. */
  surroundingRects: Rect[];
}

/** The recorded floor, the last rocket of every line launched for an iteration with a title. */
function launchedWithTitles(launchTitle: string): FloorLayout {
  const { floorConfiguration, floorSnapshot } = recordedFloors.rocketAndTrainColumns;
  const lineFloors = floorSnapshot.line_floors.map((lineFloor) => ({
    ...lineFloor,
    silo: { ...lineFloor.silo, launched_rockets: lineFloor.silo.launched_rockets.map((rocket) => ({ ...rocket, title: launchTitle })) },
  }));
  return layoutFloor(floorConfiguration, { ...floorSnapshot, line_floors: lineFloors });
}

async function drawRocketColumns(floorLayout: FloorLayout): Promise<DrawnRocketColumns> {
  const scene = await sceneWithoutRenderer({ viewSize: { width: 1280, height: 800 }, reducedMotion: true });
  scene.floorScene.show(floorLayout, { travels: [], appear: [], vanish: [] });
  scene.tick(0);
  const world = scene.stage.children[0]!;
  const drawnObjects = drawnWithin(scene.stage);
  const rocketSilos = drawnObjects.filter((drawnObject) => drawnObject instanceof RocketSilo);
  const exitNameTexts = drawnObjects.filter((drawnObject) => drawnObject instanceof Text && drawnObject.parent instanceof Chest);
  const solidRects = [...floorLayout.silos, ...floorLayout.stations, ...floorLayout.chests].map(({ rect }) => inPixels(rect));
  return {
    rocketSiloTexts: rocketSilos.map((rocketSilo) => {
      const [nameText, , , launchText] = rocketSilo.children.filter((child) => child instanceof Text);
      return { rocketSilo, nameRect: boundsOnFloor(nameText!, world), launchRect: boundsOnFloor(launchText!, world) };
    }),
    trackGroundRects: floorLayout.tracks.flatMap((track) => sidesOf(track).map(groundOf)).map(inPixels),
    surroundingRects: [...solidRects, ...exitNameTexts.map((exitNameText) => boundsOnFloor(exitNameText, world))],
  };
}

describe.each([
  { launch: "dated", launchTitle: "" },
  { launch: "titled", launchTitle: "Second sprint of November" },
])("the texts around the rocket silos of columns, their last launch $launch", ({ launchTitle }) => {
  let drawnRocketColumns: DrawnRocketColumns;

  beforeAll(async () => {
    drawnRocketColumns = await drawRocketColumns(launchedWithTitles(launchTitle));
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("are drawn for each of the eight", () => {
    expect(drawnRocketColumns.rocketSiloTexts).toHaveLength(8);
  });

  it("stay off the tracks", () => {
    expect(drawnRocketColumns.trackGroundRects.length).toBeGreaterThan(0);
    for (const { rocketSilo, nameRect, launchRect } of drawnRocketColumns.rocketSiloTexts) {
      const touchedGroundRects = drawnRocketColumns.trackGroundRects.filter((groundRect) => overlaps(groundRect, nameRect) || overlaps(groundRect, launchRect));
      expect(touchedGroundRects, rocketSilo.layout.lineKey).toEqual([]);
    }
  });

  it("overlap nothing standing around them", () => {
    for (const { rocketSilo, nameRect, launchRect } of drawnRocketColumns.rocketSiloTexts) {
      const overlappedRects = drawnRocketColumns.surroundingRects.filter((surroundingRect) => overlaps(surroundingRect, nameRect) || overlaps(surroundingRect, launchRect));
      expect(overlappedRects, rocketSilo.layout.lineKey).toEqual([]);
    }
  });
});

it("a silo drawn on a column, then on a row, is written as one drawn on a row from the start", () => {
  const siloLayout = layoutFloor(recordedFloors.rocketColumnDownAlone.floorConfiguration, recordedFloors.rocketColumnDownAlone.floorSnapshot).silos[0]!;
  const movedRocketSilo = new RocketSilo(siloLayout, "down");
  movedRocketSilo.update(siloLayout, null);
  expect([...writtenDrawing(movedRocketSilo).values()]).toEqual([...writtenDrawing(new RocketSilo(siloLayout, null)).values()]);
});
