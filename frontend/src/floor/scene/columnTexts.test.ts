// The texts around the columns as they are drawn, wrapped and shrunk: the name and the warning of each station, the name and the last launch or departure
// of each rocket silo and platform, the name of each line and of its storage. They are measured against what they must not touch.
import { type Bounds, type Container, type ContainerChild, CanvasTextMetrics, Text } from "pixi.js";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import type { Line } from "../../api/generated/Line";
import type { LineFloor } from "../../api/generated/LineFloor";
import type { Rocket } from "../../api/generated/Rocket";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { StationState } from "../../api/servedList/StationState";
import { StepRequirement } from "../../api/servedList/StepRequirement";
import { closeColumnsFloor } from "../layout/fixtures/closeColumnsFloor";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { RecordedFloorName } from "../layout/fixtures/RecordedFloorName";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { groundOf } from "../layout/fixtures/trackSides";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import { type Point, type Rect, contains, overlaps } from "../layout/geometry";
import type { ColumnLayout, SiloLayout, StationLayout, LineNameLayout, BeltLayout, StorageLayout, ParkedTankLayout, SpillLayout, ChestLayout } from "../layout/line/lineLayout";
import { sidesOf } from "../layout/track/trackSide";
import { Chest } from "./Chest";
import { type SceneWithoutRenderer, sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { writtenDrawing } from "./fixtures/writtenDrawing";
import { TILE } from "./floorPalette";
import { LineName } from "./LineName";
import { Machine } from "./Machine";
import { OutputGate } from "./OutputGate";
import { RocketSilo } from "./RocketSilo";
import { StationBlock } from "./StationBlock";
import { StorageTank } from "./StorageTank";
import { TrainPlatform } from "./TrainPlatform";
import type { Step } from "../../api/generated/Step";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { TrackLayout } from "../layout/track/trackLayout";
import type { ColumnFlow } from "../layout/ColumnFlow";
import type { FactoryLayout } from "../layout/factory/factoryLayout";
import type { GroupLayout } from "../layout/factory/columnFactoryLayout";

const DETAILED_PIXELS_PER_TILE: number = 40;
const SIMPLIFIED_PIXELS_PER_TILE: number = 10;

/** A text or a part of the floor as drawn, in pixels of the floor, whatever the view shows of it. */
interface DrawnPart {
  /** The line it belongs to, and what it is, for the message of a failed test. */
  lineKey: string;
  partName: string;
  rect: Rect;
}

interface LineNameWithKey {
  lineKey: string;
  lineName: Container;
}

interface DrawnColumns {
  floorLayout: FloorLayout;
  siloNames: DrawnPart[];
  lastLaunches: DrawnPart[];
  stepNames: DrawnPart[];
  stationWarnings: DrawnPart[];
  /** The last launches, and the warnings of the stations, as the texts that write them. */
  lastLaunchTexts: Text[];
  stationWarningTexts: Text[];
  lineNames: DrawnPart[];
  storageNames: DrawnPart[];
  /** The names of the silos, platforms and lines, as the texts that write them. */
  writtenNames: { lineKey: string; nameText: Text }[];
  belts: DrawnPart[];
  /** Each with its own texts, on the detailed and on the simplified floor. */
  stations: DrawnPart[];
  /** The bodies of the machines, the storages, the parked tanks and the spilled items, without their texts. */
  partsOnGround: DrawnPart[];
  outputGates: DrawnPart[];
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
  return displayObject.children.filter((child: ContainerChild): child is Text => child instanceof Text);
}

/** The lines of a text as they are drawn. */
function drawnLinesOf(text: Text): string[] {
  return CanvasTextMetrics.measureText(text.text, text.style).lines;
}

/** What a floor tells of the last rocket or train of a line. */
type LastLaunch = Pick<Rocket, "title" | "work_item_count">;

/** Every station has a long name, a closed output gate, and work items lacking what its step requires; the last rocket or train of every line left as given. */
function withStationTextsAndLastLaunch({ floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot, lastLaunch: LastLaunch): FloorConfigurationWithSnapshot {
  const lines: Line[] = floorConfiguration.lines.map((line: Line): Line => ({ ...line, steps: line.steps.map((step: Step): Step => ({ ...step, name: "Validation of the answer by the client", requires: [StepRequirement.MergeRequest, StepRequirement.Reviewer] })) }));
  const line_floors: LineFloor[] = floorSnapshot.line_floors.map((lineFloor: LineFloor): LineFloor => ({
    ...lineFloor,
    station_floors: lineFloor.station_floors.map((stationFloor: StationFloor): StationFloor => ({ ...stationFloor, station_state: StationState.Blocked, work_item_count_lacking_requirement: 12 })),
    silo: { ...lineFloor.silo, launched_rockets: lineFloor.silo.launched_rockets.map((rocket: Rocket): Rocket => ({ ...rocket, ...lastLaunch })) },
  }));
  return { floorConfiguration: { ...floorConfiguration, lines }, floorSnapshot: { ...floorSnapshot, line_floors } };
}

async function drawColumns({ floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot, pixelsPerTile: number): Promise<DrawnColumns> {
  const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
  const scene: SceneWithoutRenderer = await sceneWithoutRenderer({ viewSize: { width: 1280, height: 800 }, reducedMotion: true });
  scene.floorScene.show(floorLayout, { travels: [], appearingWorkItemIds: [], vanishingWorkItemIds: [] });
  scene.floorScene.lookAt(0, 0, pixelsPerTile);
  scene.tick(0);

  const world: ContainerChild = scene.stage.children[0]!;
  const drawnPart = (lineKey: string, partName: string, displayObject: Container): DrawnPart => {
    const { x, y, width, height }: Bounds = displayObject.getBounds();
    return { lineKey, partName, rect: { x: (x - world.x) / world.scale.x, y: (y - world.y) / world.scale.y, w: width / world.scale.x, h: height / world.scale.y } };
  };
  const drawnObjects: Container[] = drawnWithin(scene.stage);
  const silos: (RocketSilo | TrainPlatform)[] = drawnObjects.filter((drawnObject: Container): drawnObject is RocketSilo | TrainPlatform => drawnObject instanceof RocketSilo || drawnObject instanceof TrainPlatform);
  const machines: Machine[] = drawnObjects.filter((drawnObject: Container): drawnObject is Machine => drawnObject instanceof Machine);
  const stationBlocks: StationBlock[] = drawnObjects.filter((drawnObject: Container): drawnObject is StationBlock => drawnObject instanceof StationBlock);
  const chestObjects: Chest[] = drawnObjects.filter((drawnObject: Container): drawnObject is Chest => drawnObject instanceof Chest);
  const storageTanks: StorageTank[] = drawnObjects.filter((drawnObject: Container): drawnObject is StorageTank => drawnObject instanceof StorageTank);
  // The names of the groups and factories are drawn as those of the lines are: the place tells them apart, the large name being a little raised.
  const lineNamesWithKey: LineNameWithKey[] = floorLayout.lineNames.flatMap(({ lineKey, at }: LineNameLayout): LineNameWithKey[] =>
    drawnObjects
      .filter((drawnObject: Container): boolean => drawnObject instanceof LineName && drawnObject.x === at.x * TILE && Math.abs(drawnObject.y - at.y * TILE) < TILE / 2)
      .map((lineName: Container): LineNameWithKey => ({ lineKey, lineName })),
  );
  return {
    floorLayout,
    siloNames: silos.map((silo: RocketSilo | TrainPlatform): DrawnPart => drawnPart(silo.layout.lineKey, "name of silo", textsOf(silo)[0]!)),
    lastLaunches: silos.map((silo: RocketSilo | TrainPlatform): DrawnPart => drawnPart(silo.layout.lineKey, "last launch", textsOf(silo)[3]!)),
    stepNames: machines.map((machine: Machine): DrawnPart => drawnPart(machine.layout.lineKey, "name of step", textsOf(machine)[1]!)),
    stationWarnings: machines.map((machine: Machine): DrawnPart => drawnPart(machine.layout.lineKey, "warning", textsOf(machine)[2]!)),
    lastLaunchTexts: silos.map((silo: RocketSilo | TrainPlatform): Text => textsOf(silo)[3]!),
    stationWarningTexts: machines.map((machine: Machine): Text => textsOf(machine)[2]!),
    lineNames: lineNamesWithKey.map(({ lineKey, lineName }: LineNameWithKey): DrawnPart => drawnPart(lineKey, "name of line", lineName)),
    writtenNames: [
      ...silos.map((silo: RocketSilo | TrainPlatform): DrawnColumns["writtenNames"][number] => ({ lineKey: silo.layout.lineKey, nameText: textsOf(silo)[0]! })),
      ...lineNamesWithKey.map(({ lineKey, lineName }: LineNameWithKey): DrawnColumns["writtenNames"][number] => ({ lineKey, nameText: textsOf(lineName)[0]! })),
    ],
    storageNames: storageTanks.map((storageTank: StorageTank): DrawnPart => drawnPart(storageTank.layout.lineKey, "name of storage", textsOf(storageTank)[0]!)),
    belts: floorLayout.belts.map(({ lineKey, rect }: BeltLayout): DrawnPart => ({ lineKey, partName: "belt", rect: inPixels(rect) })),
    stations: [
      ...machines.map((machine: Machine): DrawnPart => drawnPart(machine.layout.lineKey, "machine", machine)),
      ...stationBlocks.map((stationBlock: StationBlock): DrawnPart => drawnPart(stationBlock.stationLayout.lineKey, "station block", stationBlock)),
    ],
    partsOnGround: [
      ...floorLayout.stations.map(({ lineKey, rect }: StationLayout): DrawnPart => ({ lineKey, partName: "machine", rect: inPixels(rect) })),
      ...floorLayout.storages.map(({ lineKey, rect }: StorageLayout): DrawnPart => ({ lineKey, partName: "storage", rect: inPixels(rect) })),
      ...floorLayout.parkedTanks.map(({ lineKey, rect }: ParkedTankLayout): DrawnPart => ({ lineKey, partName: "parked tank", rect: inPixels(rect) })),
      ...floorLayout.spills.map(({ lineKey, rect }: SpillLayout): DrawnPart => ({ lineKey, partName: "spilled items", rect: inPixels(rect) })),
    ],
    outputGates: machines.map((machine: Machine): DrawnPart => drawnPart(machine.layout.lineKey, "output gate", machine.children.find((child: ContainerChild): child is OutputGate => child instanceof OutputGate)!)),
    chests: floorLayout.chests.map(({ lineKey, rect }: ChestLayout): DrawnPart => ({ lineKey, partName: "chest", rect: inPixels(rect) })),
    exitNames: chestObjects.map((chest: Chest, index: number): DrawnPart => drawnPart(floorLayout.chests[index]!.lineKey, "name of exit", textsOf(chest)[0]!)),
    silos: floorLayout.silos.map(({ lineKey, rect }: SiloLayout): DrawnPart => ({ lineKey, partName: "silo", rect: inPixels(rect) })),
    trackGroundRects: floorLayout.tracks.flatMap((track: TrackLayout): Rect[] => sidesOf(track).map(groundOf)).map(inPixels),
  };
}

const TEXT_FLOORS: Record<string, FloorConfigurationWithSnapshot> = {
  "close columns with long names": closeColumnsFloor(),
  "columns with exits": recordedFloors[RecordedFloorName.ColumnsWithExits],
  "columns with parked tanks and spilled items": recordedFloors[RecordedFloorName.RocketAndTrainColumns],
};
const LAST_LAUNCHES: Record<string, LastLaunch> = {
  dated: { title: "", work_item_count: 0 },
  "dated, with a wide count": { title: "", work_item_count: 1234567 },
  "with a title": { title: "Second sprint of November", work_item_count: 141 },
  "with a title of one long word": { title: "Stabilisierungsiteration", work_item_count: 1234567 },
  "with a title of many words": { title: "Second sprint of November, for the stabilisation of the client portal and the end of the migration of the billing", work_item_count: 1234567 },
};

interface TextCase {
  floorName: string;
  floor: FloorConfigurationWithSnapshot;
  launchName: string;
  lastLaunch: LastLaunch;
  pixelsPerTile: number;
}

const textCases: TextCase[] = Object.entries(TEXT_FLOORS).flatMap(([floorName, floor]: [string, FloorConfigurationWithSnapshot]): TextCase[] =>
  Object.entries(LAST_LAUNCHES).flatMap(([launchName, lastLaunch]: [string, LastLaunch]): TextCase[] =>
    [DETAILED_PIXELS_PER_TILE, SIMPLIFIED_PIXELS_PER_TILE].map((pixelsPerTile: number): TextCase => ({ floorName, floor, launchName, lastLaunch, pixelsPerTile })),
  ),
);

describe.each(textCases)("on $floorName, the last launch $launchName, at $pixelsPerTile pixels per tile", ({ floor, lastLaunch, pixelsPerTile }: TextCase): void => {
  let drawnColumns: DrawnColumns;

  beforeAll(async (): Promise<void> => {
    drawnColumns = await drawColumns(withStationTextsAndLastLaunch(floor, lastLaunch), pixelsPerTile);
  });

  afterEach((): void => {
    vi.unstubAllGlobals();
  });

  it("no line of a last launch or departure starts with the colon", (): void => {
    const drawnLines: string[] = drawnColumns.lastLaunchTexts.flatMap(drawnLinesOf);
    expect(drawnLines.filter((drawnLine: string): boolean => drawnLine.trimStart().startsWith(":"))).toEqual([]);
  });

  it("the count of a last launch or departure is on the line of the last word before it", (): void => {
    const lastLines: string[] = drawnColumns.lastLaunchTexts.map((text: Text): string => drawnLinesOf(text).at(-1)!);
    expect(lastLines.filter((lastLine: string): boolean => !/[^\s:]:\s\d+$/.test(lastLine))).toEqual([]);
  });

  it("the last launches, the departures and the warnings of the stations break between words only", (): void => {
    const { lastLaunchTexts, stationWarningTexts }: DrawnColumns = drawnColumns;
    for (const text of [...lastLaunchTexts, ...stationWarningTexts]) {
      expect(drawnLinesOf(text).join(" ")).toBe(text.text);
    }
  });

  describe.each([FactoryFlow.Down, FactoryFlow.Up] as const)("of the columns flowing %s", (columnFlow: ColumnFlow): void => {
    const flowing = (drawnParts: DrawnPart[]): DrawnPart[] => drawnParts.filter(({ lineKey }: DrawnPart): boolean => lineKey.endsWith(`-${columnFlow}`));

    /** Of each text, the parts it touches. */
    function touchedParts(texts: DrawnPart[], surroundingParts: DrawnPart[]): string[] {
      return texts.flatMap((text: DrawnPart): string[] =>
        surroundingParts
          .filter((surroundingPart: DrawnPart): boolean => surroundingPart !== text && overlaps(surroundingPart.rect, text.rect))
          .map((surroundingPart: DrawnPart): string => `${text.partName} ${text.lineKey} touches ${surroundingPart.partName} ${surroundingPart.lineKey}`),
      );
    }

    /** The texts that reach out of the frame of their group or, outside any group, out of the walls of their factory. */
    function textsOutOfFrame(texts: DrawnPart[]): string[] {
      const { groups, columns, factories }: FloorLayout = drawnColumns.floorLayout;
      return texts
        .filter(({ lineKey, rect }: DrawnPart): boolean => {
          const column: ColumnLayout = columns.find((candidate: ColumnLayout): boolean => candidate.lineKey === lineKey)!;
          const columnTopPoint: Point = { x: column.x, y: column.top };
          const frameRect: Rect = inPixels([...groups, ...factories].map((framed: FactoryLayout | GroupLayout): Rect => framed.rect).find((candidateRect: Rect): boolean => contains(candidateRect, columnTopPoint))!);
          return !contains(frameRect, rect) || !contains(frameRect, { x: rect.x + rect.w, y: rect.y + rect.h });
        })
        .map(({ partName, lineKey }: DrawnPart): string => `${partName} ${lineKey}`);
    }

    it("every text to measure is drawn", (): void => {
      const lineCount: number = new Set(flowing(drawnColumns.silos).map(({ lineKey }: DrawnPart): string => lineKey)).size;
      expect(lineCount).toBeGreaterThan(0);
      expect(flowing(drawnColumns.siloNames)).toHaveLength(lineCount);
      expect(flowing(drawnColumns.lastLaunches)).toHaveLength(lineCount);
      // One on the detailed floor, one on the simplified one.
      expect(flowing(drawnColumns.lineNames)).toHaveLength(2 * lineCount);
      const everyText: DrawnPart[] = [...drawnColumns.siloNames, ...drawnColumns.lastLaunches, ...drawnColumns.lineNames, ...drawnColumns.storageNames, ...drawnColumns.exitNames];
      expect(everyText.filter(({ rect }: DrawnPart): boolean => !(rect.w > 0 && rect.h > 0))).toEqual([]);
    });

    it("each station has its name and its warning", (): void => {
      const stationCount: number = flowing(drawnColumns.partsOnGround).filter(({ partName }: DrawnPart): boolean => partName === "machine").length;
      expect(stationCount).toBeGreaterThan(0);
      expect(flowing(drawnColumns.stepNames).filter(({ rect }: DrawnPart): boolean => rect.w > 0 && rect.h > 0)).toHaveLength(stationCount);
      expect(flowing(drawnColumns.stationWarnings).filter(({ rect }: DrawnPart): boolean => rect.w > 0 && rect.h > 0)).toHaveLength(stationCount);
    });

    it("the names and the warnings of the stations touch no belt", (): void => {
      expect(touchedParts(flowing([...drawnColumns.stepNames, ...drawnColumns.stationWarnings]), drawnColumns.belts)).toEqual([]);
    });

    it("the names and the warnings of the stations touch nothing standing on the floor nor any other text", (): void => {
      const { stepNames, stationWarnings, partsOnGround, outputGates, silos, chests, exitNames, siloNames, lastLaunches, storageNames }: DrawnColumns = drawnColumns;
      const surroundingParts: DrawnPart[] = [...stepNames, ...stationWarnings, ...partsOnGround, ...outputGates, ...silos, ...chests, ...exitNames, ...siloNames, ...lastLaunches, ...storageNames];
      expect(touchedParts(flowing([...stepNames, ...stationWarnings]), surroundingParts)).toEqual([]);
    });

    it("the names and the warnings of the stations stay out of the other columns", (): void => {
      const { stepNames, stationWarnings, floorLayout }: DrawnColumns = drawnColumns;
      const columnGrounds: DrawnPart[] = floorLayout.columns.map(({ lineKey, left, right, top, bottom }: ColumnLayout): DrawnPart => ({ lineKey, partName: "column", rect: inPixels({ x: left, y: top, w: right - left, h: bottom - top }) }));
      const touchedColumns: string[] = flowing([...stepNames, ...stationWarnings]).flatMap((text: DrawnPart): string[] => touchedParts([text], columnGrounds.filter(({ lineKey }: DrawnPart): boolean => lineKey !== text.lineKey)));
      expect(touchedColumns).toEqual([]);
    });

    it("the names and the warnings of the stations stay inside the frame of their group, or the walls", (): void => {
      expect(textsOutOfFrame(flowing([...drawnColumns.stepNames, ...drawnColumns.stationWarnings]))).toEqual([]);
    });

    it("the last launches and departures touch no silo, platform, station, exit nor other text", (): void => {
      const { silos, stations, chests, exitNames, siloNames, lastLaunches }: DrawnColumns = drawnColumns;
      expect(touchedParts(flowing(lastLaunches), [...silos, ...stations, ...chests, ...exitNames, ...siloNames, ...lastLaunches])).toEqual([]);
    });

    it("the last launches and departures stay inside the frame of their group, or the walls", (): void => {
      expect(textsOutOfFrame(flowing(drawnColumns.lastLaunches))).toEqual([]);
    });

    it("the names of the silos and platforms touch no belt", (): void => {
      expect(touchedParts(flowing(drawnColumns.siloNames), drawnColumns.belts)).toEqual([]);
    });

    it("the names of the silos and platforms touch no silo, platform, exit, nor station with its texts", (): void => {
      const { silos, stations, chests, exitNames, siloNames }: DrawnColumns = drawnColumns;
      expect(touchedParts(flowing(siloNames), [...silos, ...stations, ...chests, ...exitNames, ...siloNames])).toEqual([]);
    });

    it("the names of the silos and platforms stay inside the frame of their group, or the walls", (): void => {
      expect(textsOutOfFrame(flowing(drawnColumns.siloNames))).toEqual([]);
    });

    it("the names and the last launches of the silos and platforms stay off the tracks", (): void => {
      expect(drawnColumns.trackGroundRects.length).toBeGreaterThan(0);
      const textsOnTrack: DrawnPart[] = flowing([...drawnColumns.siloNames, ...drawnColumns.lastLaunches]).filter(({ rect }: DrawnPart): boolean => drawnColumns.trackGroundRects.some((groundRect: Rect): boolean => overlaps(groundRect, rect)));
      expect(textsOnTrack).toEqual([]);
    });

    it("the names of the lines and of their storages stay inside the frame of their group, or the walls", (): void => {
      expect(textsOutOfFrame(flowing([...drawnColumns.lineNames, ...drawnColumns.storageNames]))).toEqual([]);
    });

    it("no name is written smaller than six tenths of its size", (): void => {
      const scales: number[] = drawnColumns.writtenNames.map(({ nameText }: DrawnColumns["writtenNames"][number]): number => nameText.scale.x);
      const SMALLEST_NAME_SCALE: number = 0.6;
      const ROUNDING_ERROR: number = 1e-9;
      expect(Math.min(...scales)).toBeGreaterThanOrEqual(SMALLEST_NAME_SCALE - ROUNDING_ERROR);
    });

    it("the names of the lines and of their storages touch no name of another column", (): void => {
      const names: DrawnPart[] = flowing([...drawnColumns.lineNames, ...drawnColumns.storageNames]);
      const namesTouchedInOtherColumns: string[] = names.flatMap((name: DrawnPart): string[] => touchedParts([name], names.filter(({ lineKey }: DrawnPart): boolean => lineKey !== name.lineKey)));
      expect(namesTouchedInOtherColumns).toEqual([]);
    });
  });
});

describe("the names of close columns", (): void => {
  let nameOf: (lineKey: string) => string;

  beforeAll(async (): Promise<void> => {
    const { writtenNames }: DrawnColumns = await drawColumns(closeColumnsFloor(), DETAILED_PIXELS_PER_TILE);
    nameOf = (lineKey: string): string => writtenNames.find((writtenName: DrawnColumns["writtenNames"][number]): boolean => writtenName.lineKey === lineKey)!.nameText.text;
  });

  afterEach((): void => {
    vi.unstubAllGlobals();
  });

  it("are cut short when they could no longer be read whole", (): void => {
    expect(nameOf("claims-down")).toBe("Answered and c…");
  });

  it("are written whole when they fit", (): void => {
    expect(nameOf("returns-down")).toBe("Done");
  });
});

describe("the last departure of a train", (): void => {
  const departureWritten = async (lastLaunch: LastLaunch): Promise<string[]> => {
    const { lastLaunchTexts }: DrawnColumns = await drawColumns(withStationTextsAndLastLaunch(closeColumnsFloor(), lastLaunch), DETAILED_PIXELS_PER_TILE);
    return drawnLinesOf(lastLaunchTexts[0]!);
  };

  afterEach((): void => {
    vi.unstubAllGlobals();
  });

  const DEPARTED_WORK_ITEM_COUNT: number = 141;

  it("keeps the count on the line of the last word", async (): Promise<void> => {
    expect(await departureWritten({ title: "Second sprint of November, end", work_item_count: DEPARTED_WORK_ITEM_COUNT })).toEqual(["Second", "sprint of", "November,", `end:\u00a0${DEPARTED_WORK_ITEM_COUNT}`]);
  });

  it("cuts a word too long to be read whole short, not the count", async (): Promise<void> => {
    expect(await departureWritten({ title: "Stabilisierungsiteration", work_item_count: DEPARTED_WORK_ITEM_COUNT })).toEqual([`Stabilis…:\u00a0${DEPARTED_WORK_ITEM_COUNT}`]);
  });
});

it("a machine drawn on a column, then on a row, is written as one drawn on a row from the start", (): void => {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = withStationTextsAndLastLaunch(recordedFloors[RecordedFloorName.RocketColumnDownAlone], LAST_LAUNCHES.dated!);
  const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
  const stationLayout: StationLayout = floorLayout.stations[0]!;
  const movedMachine: Machine = new Machine(stationLayout, floorLayout.columns[0]!);
  movedMachine.update(stationLayout, null);
  expect([...writtenDrawing(movedMachine).values()]).toEqual([...writtenDrawing(new Machine(stationLayout, null)).values()]);
});

it("a silo drawn on a column, then on a row, is written as one drawn on a row from the start", (): void => {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketColumnDownAlone];
  const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
  const siloLayout: SiloLayout = floorLayout.silos[0]!;
  const movedRocketSilo: RocketSilo = new RocketSilo(siloLayout, floorLayout.columns[0]!);
  movedRocketSilo.update(siloLayout, null);
  expect([...writtenDrawing(movedRocketSilo).values()]).toEqual([...writtenDrawing(new RocketSilo(siloLayout, null)).values()]);
});
