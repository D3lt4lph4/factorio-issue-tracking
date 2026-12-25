// The texts around the columns as they are drawn, wrapped and shrunk: the name and the last launch or departure of each rocket silo and platform,
// the name of each line and of its storage. They are measured against what they must not touch.
import { type Container, Text } from "pixi.js";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import type { Rocket } from "../../api/generated/Rocket";
import { closeColumnsFloor } from "../layout/fixtures/closeColumnsFloor";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { groundOf } from "../layout/fixtures/trackSides";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import { contains, overlaps, type Rect } from "../layout/geometry";
import { sidesOf } from "../layout/track/trackSide";
import { Chest } from "./Chest";
import { sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { writtenDrawing } from "./fixtures/writtenDrawing";
import { TILE } from "./floorPalette";
import { LineName } from "./LineName";
import { Machine } from "./Machine";
import { RocketSilo } from "./RocketSilo";
import { StationBlock } from "./StationBlock";
import { StorageTank } from "./StorageTank";
import { TrainPlatform } from "./TrainPlatform";

const DETAILED_PIXELS_PER_TILE = 40;
const SIMPLIFIED_PIXELS_PER_TILE = 10;

/** A text or a part of the floor as drawn, in pixels of the floor, whatever the view shows of it. */
interface DrawnPart {
  /** The line it belongs to, and what it is, for the message of a failed test. */
  lineKey: string;
  partName: string;
  rect: Rect;
}

interface DrawnColumns {
  floorLayout: FloorLayout;
  siloNames: DrawnPart[];
  lastLaunches: DrawnPart[];
  lineNames: DrawnPart[];
  storageNames: DrawnPart[];
  /** The names of the silos, platforms and lines, as the texts that write them. */
  writtenNames: { lineKey: string; nameText: Text }[];
  belts: DrawnPart[];
  /** Each with its own texts, on the detailed and on the simplified floor. */
  stations: DrawnPart[];
  chests: DrawnPart[];
  exitNames: DrawnPart[];
  silos: DrawnPart[];
  trackGroundRects: Rect[];
}

function inPixels({ x, y, w, h }: Rect): Rect {
  return { x: x * TILE, y: y * TILE, w: w * TILE, h: h * TILE };
}

function drawnWithin(displayObject: Container): Container[] {
  return [displayObject, ...displayObject.children.flatMap(drawnWithin)];
}

function textsOf(displayObject: Container): Text[] {
  return displayObject.children.filter((child) => child instanceof Text);
}

/** Every station has work items lacking what its step requires, written under its machine; the last rocket or train of every line left as given. */
function withLastLaunch({ floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot, lastLaunch: Pick<Rocket, "title" | "work_item_count">): FloorConfigurationWithSnapshot {
  const lines = floorConfiguration.lines.map((line) => ({ ...line, steps: line.steps.map((step) => ({ ...step, requires: ["reviewer" as const] })) }));
  const line_floors = floorSnapshot.line_floors.map((lineFloor) => ({
    ...lineFloor,
    station_floors: lineFloor.station_floors.map((stationFloor) => ({ ...stationFloor, work_item_count_lacking_requirement: 2 })),
    silo: { ...lineFloor.silo, launched_rockets: lineFloor.silo.launched_rockets.map((rocket) => ({ ...rocket, ...lastLaunch })) },
  }));
  return { floorConfiguration: { ...floorConfiguration, lines }, floorSnapshot: { ...floorSnapshot, line_floors } };
}

async function drawColumns({ floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot, pixelsPerTile: number): Promise<DrawnColumns> {
  const floorLayout = layoutFloor(floorConfiguration, floorSnapshot);
  const scene = await sceneWithoutRenderer({ viewSize: { width: 1280, height: 800 }, reducedMotion: true });
  scene.floorScene.show(floorLayout, { travels: [], appear: [], vanish: [] });
  scene.floorScene.lookAt(0, 0, pixelsPerTile);
  scene.tick(0);

  const world = scene.stage.children[0]!;
  const drawnPart = (lineKey: string, partName: string, displayObject: Container): DrawnPart => {
    const { x, y, width, height } = displayObject.getBounds();
    return { lineKey, partName, rect: { x: (x - world.x) / world.scale.x, y: (y - world.y) / world.scale.y, w: width / world.scale.x, h: height / world.scale.y } };
  };
  const drawnObjects = drawnWithin(scene.stage);
  const silos = drawnObjects.filter((drawnObject) => drawnObject instanceof RocketSilo || drawnObject instanceof TrainPlatform);
  const machines = drawnObjects.filter((drawnObject) => drawnObject instanceof Machine);
  const stationBlocks = drawnObjects.filter((drawnObject) => drawnObject instanceof StationBlock);
  const chestObjects = drawnObjects.filter((drawnObject) => drawnObject instanceof Chest);
  const storageTanks = drawnObjects.filter((drawnObject) => drawnObject instanceof StorageTank);
  // The names of the groups and factories are drawn as those of the lines are: the place tells them apart, the large name being a little raised.
  const lineNamesWithKey = floorLayout.lineNames.flatMap(({ lineKey, at }) =>
    drawnObjects
      .filter((drawnObject) => drawnObject instanceof LineName && drawnObject.x === at.x * TILE && Math.abs(drawnObject.y - at.y * TILE) < TILE / 2)
      .map((lineName) => ({ lineKey, lineName })),
  );
  return {
    floorLayout,
    siloNames: silos.map((silo) => drawnPart(silo.layout.lineKey, "name of silo", textsOf(silo)[0]!)),
    lastLaunches: silos.map((silo) => drawnPart(silo.layout.lineKey, "last launch", textsOf(silo)[3]!)),
    lineNames: lineNamesWithKey.map(({ lineKey, lineName }) => drawnPart(lineKey, "name of line", lineName)),
    writtenNames: [
      ...silos.map((silo) => ({ lineKey: silo.layout.lineKey, nameText: textsOf(silo)[0]! })),
      ...lineNamesWithKey.map(({ lineKey, lineName }) => ({ lineKey, nameText: textsOf(lineName)[0]! })),
    ],
    storageNames: storageTanks.map((storageTank) => drawnPart(storageTank.layout.lineKey, "name of storage", textsOf(storageTank)[0]!)),
    belts: floorLayout.belts.map(({ lineKey, rect }) => ({ lineKey, partName: "belt", rect: inPixels(rect) })),
    stations: [
      ...machines.map((machine) => drawnPart(machine.layout.lineKey, "machine", machine)),
      ...stationBlocks.map((stationBlock) => drawnPart(stationBlock.stationLayout.lineKey, "station block", stationBlock)),
    ],
    chests: floorLayout.chests.map(({ lineKey, rect }) => ({ lineKey, partName: "chest", rect: inPixels(rect) })),
    exitNames: chestObjects.map((chest, index) => drawnPart(floorLayout.chests[index]!.lineKey, "name of exit", textsOf(chest)[0]!)),
    silos: floorLayout.silos.map(({ lineKey, rect }) => ({ lineKey, partName: "silo", rect: inPixels(rect) })),
    trackGroundRects: floorLayout.tracks.flatMap((track) => sidesOf(track).map(groundOf)).map(inPixels),
  };
}

const TEXT_FLOORS = {
  "close columns with long names": closeColumnsFloor(),
  "columns with exits": recordedFloors.columnsWithExits,
  "columns with parked tanks and spilled items": recordedFloors.rocketAndTrainColumns,
};
const LAST_LAUNCHES = {
  dated: { title: "", work_item_count: 0 },
  "dated, with a wide count": { title: "", work_item_count: 1234567 },
  "with a title": { title: "Second sprint of November", work_item_count: 141 },
  "with a title of one long word": { title: "Stabilisierungsiteration", work_item_count: 1234567 },
  "with a title of many words": { title: "Second sprint of November, for the stabilisation of the client portal and the end of the migration of the billing", work_item_count: 1234567 },
};

const textCases = Object.entries(TEXT_FLOORS).flatMap(([floorName, floor]) =>
  Object.entries(LAST_LAUNCHES).flatMap(([launchName, lastLaunch]) =>
    [DETAILED_PIXELS_PER_TILE, SIMPLIFIED_PIXELS_PER_TILE].map((pixelsPerTile) => ({ floorName, floor, launchName, lastLaunch, pixelsPerTile })),
  ),
);

describe.each(textCases)("on $floorName, the last launch $launchName, at $pixelsPerTile pixels per tile", ({ floor, lastLaunch, pixelsPerTile }) => {
  let drawnColumns: DrawnColumns;

  beforeAll(async () => {
    drawnColumns = await drawColumns(withLastLaunch(floor, lastLaunch), pixelsPerTile);
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  describe.each(["down", "up"] as const)("of the columns flowing %s", (columnFlow) => {
    const flowing = (drawnParts: DrawnPart[]) => drawnParts.filter(({ lineKey }) => lineKey.endsWith(`-${columnFlow}`));

    /** Of each text, the parts it touches. */
    function touchedParts(texts: DrawnPart[], surroundingParts: DrawnPart[]): string[] {
      return texts.flatMap((text) =>
        surroundingParts
          .filter((surroundingPart) => surroundingPart !== text && overlaps(surroundingPart.rect, text.rect))
          .map((surroundingPart) => `${text.partName} ${text.lineKey} touches ${surroundingPart.partName} ${surroundingPart.lineKey}`),
      );
    }

    /** The texts that reach out of the frame of their group or, outside any group, out of the walls of their factory. */
    function textsOutOfFrame(texts: DrawnPart[]): string[] {
      const { groups, columns, factories } = drawnColumns.floorLayout;
      return texts
        .filter(({ lineKey, rect }) => {
          const column = columns.find((candidate) => candidate.lineKey === lineKey)!;
          const columnTopPoint = { x: column.x, y: column.top };
          const frameRect = inPixels([...groups, ...factories].map((framed) => framed.rect).find((candidateRect) => contains(candidateRect, columnTopPoint))!);
          return !contains(frameRect, rect) || !contains(frameRect, { x: rect.x + rect.w, y: rect.y + rect.h });
        })
        .map(({ partName, lineKey }) => `${partName} ${lineKey}`);
    }

    it("every text to measure is drawn", () => {
      const lineCount = new Set(flowing(drawnColumns.silos).map(({ lineKey }) => lineKey)).size;
      expect(lineCount).toBeGreaterThan(0);
      expect(flowing(drawnColumns.siloNames)).toHaveLength(lineCount);
      expect(flowing(drawnColumns.lastLaunches)).toHaveLength(lineCount);
      // One on the detailed floor, one on the simplified one.
      expect(flowing(drawnColumns.lineNames)).toHaveLength(2 * lineCount);
      const everyText = [...drawnColumns.siloNames, ...drawnColumns.lastLaunches, ...drawnColumns.lineNames, ...drawnColumns.storageNames, ...drawnColumns.exitNames];
      expect(everyText.filter(({ rect }) => !(rect.w > 0 && rect.h > 0))).toEqual([]);
    });

    it("the last launches and departures touch no silo, platform, station, exit nor other text", () => {
      const { silos, stations, chests, exitNames, siloNames, lastLaunches } = drawnColumns;
      expect(touchedParts(flowing(lastLaunches), [...silos, ...stations, ...chests, ...exitNames, ...siloNames, ...lastLaunches])).toEqual([]);
    });

    it("the last launches and departures stay inside the frame of their group, or the walls", () => {
      expect(textsOutOfFrame(flowing(drawnColumns.lastLaunches))).toEqual([]);
    });

    it("the names of the silos and platforms touch no belt", () => {
      expect(touchedParts(flowing(drawnColumns.siloNames), drawnColumns.belts)).toEqual([]);
    });

    it("the names of the silos and platforms touch no silo, platform, exit, nor station with its texts", () => {
      const { silos, stations, chests, exitNames, siloNames } = drawnColumns;
      expect(touchedParts(flowing(siloNames), [...silos, ...stations, ...chests, ...exitNames, ...siloNames])).toEqual([]);
    });

    it("the names of the silos and platforms stay inside the frame of their group, or the walls", () => {
      expect(textsOutOfFrame(flowing(drawnColumns.siloNames))).toEqual([]);
    });

    it("the names and the last launches of the silos and platforms stay off the tracks", () => {
      expect(drawnColumns.trackGroundRects.length).toBeGreaterThan(0);
      const textsOnTrack = flowing([...drawnColumns.siloNames, ...drawnColumns.lastLaunches]).filter(({ rect }) => drawnColumns.trackGroundRects.some((groundRect) => overlaps(groundRect, rect)));
      expect(textsOnTrack).toEqual([]);
    });

    it("the names of the lines and of their storages stay inside the frame of their group, or the walls", () => {
      expect(textsOutOfFrame(flowing([...drawnColumns.lineNames, ...drawnColumns.storageNames]))).toEqual([]);
    });

    it("no name is written smaller than six tenths of its size", () => {
      const scales = drawnColumns.writtenNames.map(({ nameText }) => nameText.scale.x);
      expect(Math.min(...scales)).toBeGreaterThanOrEqual(0.6 - 1e-9);
    });

    it("the names of the lines and of their storages touch no name of another column", () => {
      const names = flowing([...drawnColumns.lineNames, ...drawnColumns.storageNames]);
      const namesTouchedInOtherColumns = names.flatMap((name) => touchedParts([name], names.filter(({ lineKey }) => lineKey !== name.lineKey)));
      expect(namesTouchedInOtherColumns).toEqual([]);
    });
  });
});

describe("the names of close columns", () => {
  let nameOf: (lineKey: string) => string;

  beforeAll(async () => {
    const { writtenNames } = await drawColumns(closeColumnsFloor(), DETAILED_PIXELS_PER_TILE);
    nameOf = (lineKey) => writtenNames.find((writtenName) => writtenName.lineKey === lineKey)!.nameText.text;
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("are cut short when they could no longer be read whole", () => {
    expect(nameOf("claims-down")).toBe("Answered and c…");
  });

  it("are written whole when they fit", () => {
    expect(nameOf("returns-down")).toBe("Done");
  });
});

it("a silo drawn on a column, then on a row, is written as one drawn on a row from the start", () => {
  const { floorConfiguration, floorSnapshot } = recordedFloors.rocketColumnDownAlone;
  const floorLayout = layoutFloor(floorConfiguration, floorSnapshot);
  const siloLayout = floorLayout.silos[0]!;
  const movedRocketSilo = new RocketSilo(siloLayout, floorLayout.columns[0]!);
  movedRocketSilo.update(siloLayout, null);
  expect([...writtenDrawing(movedRocketSilo).values()]).toEqual([...writtenDrawing(new RocketSilo(siloLayout, null)).values()]);
});
