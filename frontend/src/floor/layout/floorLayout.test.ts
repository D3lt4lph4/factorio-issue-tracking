import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorWorkItem } from "../../api/generated/FloorWorkItem";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { ParkedTank } from "../../api/generated/ParkedTank";
import type { LineFloor } from "../../api/generated/LineFloor";
import type { Line } from "../../api/generated/Line";
import type { Silo } from "../../api/generated/Silo";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { StrayWorkItem } from "../../api/generated/StrayWorkItem";
import { BeltState } from "../../api/servedList/BeltState";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { FeatureSourceKind } from "../../api/servedList/FeatureSourceKind";
import { LineDestinationKind } from "../../api/servedList/LineDestinationKind";
import { Shipping } from "../../api/servedList/Shipping";
import { StationState } from "../../api/servedList/StationState";
import { WorkItemPlace } from "../../api/servedList/WorkItemPlace";
import { madeUpStrayWorkItem } from "../../stray/fixtures/strayWorkItem";
import { madeUpFloorWorkItem } from "../fixtures/floorWorkItem";
import { lineFloorOf } from "../lineFloorOf";
import { BeltJunctionKind } from "./BeltJunctionKind";
import type { FactoryLayout } from "./factory/factoryLayout";
import type { BeltJunctionLayout, MergerLayout } from "./feederLayout";
import { type FloorConfigurationWithSnapshot, FIRST_EXIT_WORK_ITEM_COUNT } from "./fixtures/madeUpFloor";
import { RecordedFloorName } from "./fixtures/RecordedFloorName";
import sampleFloorConfiguration from "./fixtures/sampleFloorConfiguration.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { recordedFloors } from "./fixtures/recordedFloors";
import { stressSnapshot } from "./fixtures/stressSnapshot";
import { type FloorLayout, layoutFloor } from "./floorLayout";
import { Flow } from "./line/Flow";
import type { BeltLayout, ChestLayout, ColumnLayout, ParkedTankLayout, RowLayout, SiloLayout, SpillLayout, StationLayout, StorageLayout, WorkItemLayout } from "./line/lineLayout";
import { CORRIDOR_BASE_WIDTH, EXIT_NAME_ROOM_HEIGHT, EXIT_NAME_WIDTH, HALF_TILE, ORE_MAX_SIDE, PLATFORM_NAME_ROOM_HEIGHT, RAIL_WIDTH, STATION_NAME_ROOM_HEIGHT, TRACK_PITCH } from "./floorMeasures";
import { groundOf } from "./fixtures/trackSides";
import { LinePart } from "./line/LinePart";
import { Side } from "./Side";
import type { TrackLayout, TrackStop } from "./track/trackLayout";
import { type TrackSide, sidesOf } from "./track/trackSide";
import { contains, overlaps, type Point, type Rect } from "./geometry";
import type { Step } from "../../api/generated/Step";
import type { Exit } from "../../api/generated/Exit";
import type { ParkedFloor } from "../../api/generated/ParkedFloor";
import type { OreLayout } from "./oreLayout";
import type { ColumnFlow } from "./ColumnFlow";
import type { GroupLayout } from "./factory/columnFactoryLayout";
import type { WagonStop } from "./track/tracksInsideFactory";
import type { ExitCount } from "../../api/generated/ExitCount";

const MAIN_FACTORY: Factory = { name: "Main", zone: { column_number: 1, row_number: 1 }, flows: FactoryFlow.Right };
/** Holds the columns flowing up. */
const CLIENTS_FACTORY: Factory = { name: "From clients", zone: { column_number: 2, row_number: 1 }, flows: FactoryFlow.Up };
/** Holds the columns flowing down. */
const OWN_FACTORY: Factory = { name: "From us", zone: { column_number: 2, row_number: 2 }, flows: FactoryFlow.Down };

/** The places of every step of a made-up line. */
const STEP_PLACE_COUNT: number = 2;
const STORAGE_CAPACITY: number = 20;

function madeUpLine(key: string, lineDestination: Line["destination"], stepCount: number): Line {
  return {
    key,
    name: `Line ${key}`,
    factory_name: MAIN_FACTORY.name,
    steps: Array.from({ length: stepCount }, (_: undefined, index: number): Step => ({
      name: `Step ${index}`,
      label: `${key}::${index}`,
      place_count: STEP_PLACE_COUNT,
      expected_days: 2,
      requires: [],
    })),
    exits: [],
    storage: null,
    main_label: `cat::${key}`,
    only: null,
    ships_by: Shipping.Rocket,
    group: null,
    parked_tanks: [],
    destination: lineDestination,
  };
}

/** A row of the main factory, shipping by rocket, of one step unless the test says how many. */
function endingLine(key: string, { stepCount = 1 }: { stepCount?: number } = {}): Line {
  return madeUpLine(key, { kind: LineDestinationKind.EndsAt, final_state: "released" }, stepCount);
}

function feedingLine(key: string, fedLineKey: string, { stepCount = 1 }: { stepCount?: number } = {}): Line {
  return madeUpLine(key, { kind: LineDestinationKind.Feeds, line_key: fedLineKey }, stepCount);
}

function byTrain(line: Line, group: string | null = null): Line {
  return { ...line, factory_name: OWN_FACTORY.name, ships_by: Shipping.Train, group };
}

function byTrainUp(line: Line, group: string | null = null): Line {
  return { ...byTrain(line, group), factory_name: CLIENTS_FACTORY.name };
}

function withExits(line: Line, { exitCount }: { exitCount: number }): Line {
  return { ...line, exits: Array.from({ length: exitCount }, (_: undefined, index: number): Exit => ({ name: `Exit ${index}`, label: `${line.key}::exit-${index}` })) };
}

function parkedTanksOf(lineKey: string): ParkedTank[] {
  return [
    { name: "Stale", label: `${lineKey}::stale` },
    { name: "Waiting", label: `${lineKey}::waiting` },
  ];
}

/** The line with the parked tank `Stale`. */
function withParkedTank(line: Line): Line {
  return { ...line, parked_tanks: parkedTanksOf(line.key).slice(0, 1) };
}

/** The line with the parked tanks `Stale` and `Waiting`. */
function withTwoParkedTanks(line: Line): Line {
  return { ...line, parked_tanks: parkedTanksOf(line.key) };
}

function withStorage(line: Line): Line {
  return { ...line, storage: { name: "Backlog", label: `${line.key}::backlog`, capacity: STORAGE_CAPACITY, priority_prefix: "priority::" } };
}

function floorConfigurationOf(lines: Line[]): FloorConfiguration {
  const factories: Factory[] = [MAIN_FACTORY, CLIENTS_FACTORY, OWN_FACTORY].filter((factory: Factory): boolean => lines.some((line: Line): boolean => line.factory_name === factory.name));
  return { gitlab: { groups: [], projects: [] }, feature_source: { kind: FeatureSourceKind.Epic }, factories, lines, main_label_priority: [], checks: [], clients: [],
    ore_factory_name: factories.includes(MAIN_FACTORY) ? MAIN_FACTORY.name : null };
}

let nextWorkItemId: number = 1;
function newWorkItemId(): number {
  nextWorkItemId += 1;
  return nextWorkItemId;
}

function stray(): StrayWorkItem {
  return madeUpStrayWorkItem(newWorkItemId());
}

function strays(workItemCount: number): StrayWorkItem[] {
  return Array.from({ length: workItemCount }, stray);
}

/** How many work items stand at each station, in the tests that need some: one more than a station takes in work, so that one waits on the belt. */
const ONE_WAITING_WORK_ITEM_COUNT: number = STEP_PLACE_COUNT + 1;
const TWO_WAITING_WORK_ITEM_COUNT: number = STEP_PLACE_COUNT + 2;
/** Every station holds one work item, in work. */
const ONE_WORK_ITEM_COUNT: number = 1;

const LOADING_WORK_ITEM_COUNT: number = 2;
const CLOSED_WORK_ITEM_COUNT: number = 7;
const RELEASED_WORK_ITEM_COUNT: number = 7;
const STORED_WORK_ITEM_COUNT: number = 5;

/** The silo of every line: a rocket loading, and one launched. */
const silo: Silo = {
  loading_rocket: { title: "", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: LOADING_WORK_ITEM_COUNT },
  loading_rocket_work_items: [],
  launched_rockets: [{ title: "", start_date: "2026-10-25", due_date: "2026-11-21", work_item_count: 5 }],
  closed_work_item_count: CLOSED_WORK_ITEM_COUNT,
};

/** A snapshot with this many work items at every station: as many in work as it has places, the rest waiting. */
function snapshot(floorConfiguration: FloorConfiguration, workItemCountAtEachStation: number = 0): FloorSnapshot {
  return {
    line_floors: floorConfiguration.lines.map((line: Line): LineFloor => ({
      key: line.key,
      station_floors: line.steps.map((step: Step): StationFloor => ({
        step_label: step.label,
        station_state: workItemCountAtEachStation === 0 ? StationState.Starved : StationState.Running,
        belt_state: BeltState.Moving,
        floor_work_items: Array.from({ length: workItemCountAtEachStation }, (_: undefined, index: number): FloorWorkItem =>
          madeUpFloorWorkItem(newWorkItemId(), { work_item_place: index < step.place_count ? WorkItemPlace.InWork : WorkItemPlace.Waiting }),
        ),
        work_item_count_lacking_requirement: 0,
      })),
      exit_counts: line.exits.map((exit: Exit): ExitCount => ({ label: exit.label, work_item_count: 3 })),
      released_work_item_count: line.destination.kind === LineDestinationKind.EndsAt ? RELEASED_WORK_ITEM_COUNT : 0,
      silo,
      spilled_work_items: [],
      parked_tank_floors: line.parked_tanks.map((tank: ParkedTank): ParkedFloor => ({ ...tank, stray_work_items: [] })),
      storage_floor: line.storage
        ? { name: line.storage.name, label: line.storage.label, capacity: line.storage.capacity, work_item_count: STORED_WORK_ITEM_COUNT, is_overflowing: false, stored_work_items: [] }
        : null,
    })),
    feature_progresses: [],
    released_work_item_count: RELEASED_WORK_ITEM_COUNT,
    open_work_item_count: 0,
    parked_work_item_count: 0,
    off_floor_work_item_count: 0,
    ore_patches: [],
  };
}

function parkedTankFloor(floorSnapshot: FloorSnapshot, lineKey: string, tankName: string): LineFloor["parked_tank_floors"][number] {
  return lineFloorOf(floorSnapshot, lineKey)!.parked_tank_floors.find(({ name }: ParkedFloor): boolean => name === tankName)!;
}

/** The ground a part of the floor takes, with the name of the part for the message of a failed test. */
interface NamedRect {
  name: string;
  rect: Rect;
}

function solidRects(floorLayout: FloorLayout): NamedRect[] {
  return [
    ...floorLayout.stations.map((station: StationLayout): NamedRect => ({ name: `station ${station.step.label}`, rect: station.rect })),
    ...floorLayout.belts.map((belt: BeltLayout, index: number): NamedRect => ({ name: `belt ${index} of ${belt.lineKey}`, rect: belt.rect })),
    ...floorLayout.mergers.map((merger: MergerLayout): NamedRect => ({ name: `merger into ${merger.intoLineKey}`, rect: merger.rect })),
    ...floorLayout.chests.map((chest: ChestLayout): NamedRect => ({ name: `chest ${chest.label} of ${chest.lineKey}`, rect: chest.rect })),
    ...floorLayout.silos.map((each: SiloLayout): NamedRect => ({ name: `silo of ${each.lineKey}`, rect: each.rect })),
    ...floorLayout.spills.map((each: SpillLayout): NamedRect => ({ name: `spill of ${each.lineKey}`, rect: each.rect })),
    ...floorLayout.parkedTanks.map((each: ParkedTankLayout): NamedRect => ({ name: `parked tank of ${each.lineKey}`, rect: each.rect })),
    ...floorLayout.ores.map((each: OreLayout): NamedRect => ({ name: `ore ${each.patch.name}`, rect: each.rect })),
    ...floorLayout.storages.map((storage: StorageLayout): NamedRect => ({ name: `storage of ${storage.lineKey}`, rect: storage.rect })),
    ...floorLayout.junctions
      .filter((junction: BeltJunctionLayout): boolean => junction.kind === BeltJunctionKind.Corner)
      .map((junction: BeltJunctionLayout): NamedRect => ({ name: `corner into ${junction.lineKey}`, rect: junction.rect })),
  ];
}

function expectNothingOverlaps(floorLayout: FloorLayout): void {
  const rects: NamedRect[] = solidRects(floorLayout);
  for (let firstIndex: number = 0; firstIndex < rects.length; firstIndex += 1) {
    for (let secondIndex: number = firstIndex + 1; secondIndex < rects.length; secondIndex += 1) {
      expect(overlaps(rects[firstIndex]!.rect, rects[secondIndex]!.rect), `${rects[firstIndex]!.name} overlaps ${rects[secondIndex]!.name}`).toBe(false);
    }
  }
}

function expectEverythingInside(floorLayout: FloorLayout): void {
  for (const { name, rect } of solidRects(floorLayout)) {
    expect(rect.x, name).toBeGreaterThanOrEqual(0);
    expect(rect.y, name).toBeGreaterThanOrEqual(0);
    expect(rect.x + rect.w, name).toBeLessThanOrEqual(floorLayout.width);
    expect(rect.y + rect.h, name).toBeLessThanOrEqual(floorLayout.height);
  }
}

function expectClearOfTracks(floorLayout: FloorLayout): void {
  const trackGroundRects: Rect[] = floorLayout.tracks.flatMap((track: TrackLayout): Rect[] => sidesOf(track).map(groundOf));
  expect(trackGroundRects.length).toBeGreaterThan(0);
  const solidRectsOnTracks: NamedRect[] = solidRects(floorLayout).filter(({ rect }: NamedRect): boolean => trackGroundRects.some((groundRect: Rect): boolean => overlaps(groundRect, rect)));
  expect(solidRectsOnTracks.map(({ name }: NamedRect): string => name)).toEqual([]);
}

/** Every item sits on the belt before its station or inside its station. */
function expectWorkItemsInPlace(floorLayout: FloorLayout): void {
  for (const workItemLayout of floorLayout.workItems) {
    const stationLayout: StationLayout = floorLayout.stations.find((candidate: StationLayout): boolean => candidate.step.label === workItemLayout.stepLabel)!;
    const beltLayout: BeltLayout = floorLayout.belts.find((candidate: BeltLayout): boolean => candidate.stepLabel === workItemLayout.stepLabel)!;
    const homeRect: Rect = workItemLayout.on === LinePart.Station ? stationLayout.rect : beltLayout.rect;
    expect(contains(homeRect, workItemLayout.centre), `item ${workItemLayout.workItem.iid} on ${workItemLayout.on} of ${workItemLayout.stepLabel}`).toBe(true);
  }
}

function stationsOf(floorLayout: FloorLayout, lineKey: string): StationLayout[] {
  return floorLayout.stations.filter((station: StationLayout): boolean => station.lineKey === lineKey);
}

function rowOf(floorLayout: FloorLayout, lineKey: string): number {
  const stationLayout: StationLayout = stationsOf(floorLayout, lineKey)[0]!;
  return stationLayout.rect.y + stationLayout.rect.h / 2;
}

describe("layoutFloor", (): void => {
  describe("a single line that ends", (): void => {
    const singleLineFloorConfiguration: FloorConfiguration = floorConfigurationOf([endingLine("dev", { stepCount: 3 })]);
    const floorLayout: FloorLayout = layoutFloor(singleLineFloorConfiguration, snapshot(singleLineFloorConfiguration, ONE_WAITING_WORK_ITEM_COUNT));
    const stationLayouts: StationLayout[] = stationsOf(floorLayout, "dev");
    const endSiloLayout: SiloLayout = floorLayout.silos[0]!;

    it("places its stations from left to right", (): void => {
      expect(stationLayouts.map((station: StationLayout): string => station.step.label)).toEqual(["dev::0", "dev::1", "dev::2"]);
      for (let index: number = 1; index < stationLayouts.length; index += 1) {
        expect(stationLayouts[index]!.rect.x).toBeGreaterThan(stationLayouts[index - 1]!.rect.x + stationLayouts[index - 1]!.rect.w);
      }
    });

    it("ends each belt at its station", (): void => {
      for (const stationLayout of stationLayouts) {
        const beltLayout: BeltLayout = floorLayout.belts.find((candidate: BeltLayout): boolean => candidate.stepLabel === stationLayout.step.label)!;
        expect(beltLayout.rect.x + beltLayout.rect.w).toBe(stationLayout.rect.x);
      }
    });

    it("is laid without any merger", (): void => {
      expect(floorLayout.mergers).toEqual([]);
    });

    it("gives the line one silo with what it released", (): void => {
      expect(floorLayout.silos).toHaveLength(1);
      expect(endSiloLayout.lineKey).toBe("dev");
      expect(endSiloLayout.label).toBe("released");
      expect(endSiloLayout.releasedWorkItemCount).toBe(RELEASED_WORK_ITEM_COUNT);
      expect(endSiloLayout.silo).toEqual(silo);
    });

    it("stands the silo after the last station", (): void => {
      expect(endSiloLayout.rect.x).toBeGreaterThan(stationLayouts.at(-1)!.rect.x + stationLayouts.at(-1)!.rect.w);
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("puts every work item on its belt or in its station", (): void => {
      expectWorkItemsInPlace(floorLayout);
    });
  });

  describe("three levels of feeders", (): void => {
    // spec -> design -> dev, ops -> dev, idea -> spec; dev ends.
    const SPEC_EXIT_COUNT: number = 1;
    const OPS_EXIT_COUNT: number = 2;
    const deepFloorConfiguration: FloorConfiguration = floorConfigurationOf([
      feedingLine("idea", "spec"),
      withExits(feedingLine("spec", "design", { stepCount: 2 }), { exitCount: SPEC_EXIT_COUNT }),
      feedingLine("design", "dev", { stepCount: 2 }),
      withExits(feedingLine("ops", "dev"), { exitCount: OPS_EXIT_COUNT }),
      endingLine("dev", { stepCount: 3 }),
    ]);
    const floorLayout: FloorLayout = layoutFloor(deepFloorConfiguration, snapshot(deepFloorConfiguration, TWO_WAITING_WORK_ITEM_COUNT));
    const leftOf = (lineKey: string): number => Math.min(...stationsOf(floorLayout, lineKey).map((station: StationLayout): number => station.rect.x));
    const rightOf = (lineKey: string): number =>
      Math.max(...stationsOf(floorLayout, lineKey).map((station: StationLayout): number => station.rect.x + station.rect.w));
    const developmentMergerLayout: MergerLayout = floorLayout.mergers.find((merger: MergerLayout): boolean => merger.intoLineKey === "dev")!;

    it("stacks each feeder to the left of the line it feeds", (): void => {
      expect(rightOf("idea")).toBeLessThan(leftOf("spec"));
      expect(rightOf("spec")).toBeLessThan(leftOf("design"));
      expect(rightOf("design")).toBeLessThan(leftOf("dev"));
      expect(rightOf("ops")).toBeLessThan(leftOf("dev"));
    });

    it("joins the feeders of each line by a merger", (): void => {
      expect(floorLayout.mergers.map((merger: MergerLayout): string => merger.intoLineKey).sort()).toEqual(["design", "dev", "spec"]);
    });

    it("puts the merger on the row of the fed line, right before its first belt", (): void => {
      expect(developmentMergerLayout.rect.y + developmentMergerLayout.rect.h / 2).toBe(rowOf(floorLayout, "dev"));
      const devIntakeBeltLayout: BeltLayout = floorLayout.belts.find((belt: BeltLayout): boolean => belt.stepLabel === "dev::0")!;
      expect(devIntakeBeltLayout.rect.x).toBe(developmentMergerLayout.rect.x + developmentMergerLayout.rect.w);
    });

    it("puts the fed line between the rows of its feeders", (): void => {
      // The feeders of dev are in different rows, dev sits between them.
      expect(rowOf(floorLayout, "design")).toBeLessThan(rowOf(floorLayout, "ops"));
      expect(rowOf(floorLayout, "dev")).toBeGreaterThanOrEqual(rowOf(floorLayout, "design"));
      expect(rowOf(floorLayout, "dev")).toBeLessThanOrEqual(rowOf(floorLayout, "ops"));
    });

    it("ends the last belt of each feeder at the merger", (): void => {
      // Each feeder's last belt ends at the merger column of the line it feeds.
      for (const feeder of ["design", "ops"]) {
        const outBeltLayout: BeltLayout = floorLayout.belts.filter((belt: BeltLayout): boolean => belt.lineKey === feeder && belt.stepLabel === null).at(-1)!;
        expect(outBeltLayout.rect.x + outBeltLayout.rect.w).toBe(developmentMergerLayout.rect.x);
      }
    });

    it("joins the rows of the feeders to the merger by collecting belts", (): void => {
      // Collector belts join the rows of the feeders to the merger.
      const collectingBeltLayouts: BeltLayout[] = floorLayout.belts.filter((belt: BeltLayout): boolean => belt.lineKey === "dev" && belt.flow !== Flow.East);
      expect(collectingBeltLayouts.map((belt: BeltLayout): Flow => belt.flow).sort()).toEqual([Flow.North, Flow.South]);
    });

    it("turns the outermost feeders onto the collecting belts through corners", (): void => {
      // The outermost feeders turn onto them through corners; the merger takes them in from both sides.
      const cornerBeltJunctionLayouts: BeltJunctionLayout[] = floorLayout.junctions.filter((junction: BeltJunctionLayout): boolean => junction.lineKey === "dev" && junction.kind === BeltJunctionKind.Corner);
      expect(cornerBeltJunctionLayouts.map((corner: BeltJunctionLayout): BeltJunctionLayout["turn"] => corner.turn).sort()).toEqual([Flow.North, Flow.South]);
      for (const cornerJunctionLayout of cornerBeltJunctionLayouts) {
        expect(cornerJunctionLayout.rect.x).toBe(developmentMergerLayout.rect.x);
      }
      expect(developmentMergerLayout.inlets).toEqual([Side.North, Side.South]);
    });

    it("lays a chest per exit", (): void => {
      expect(floorLayout.chests).toHaveLength(SPEC_EXIT_COUNT + OPS_EXIT_COUNT);
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("puts every work item on its belt or in its station", (): void => {
      expectWorkItemsInPlace(floorLayout);
    });
  });

  describe("a factory with two separate flows", (): void => {
    const twoFlowsFloorConfiguration: FloorConfiguration = floorConfigurationOf([feedingLine("a", "b"), endingLine("b"), endingLine("c", { stepCount: 2 })]);
    const floorLayout: FloorLayout = layoutFloor(twoFlowsFloorConfiguration, snapshot(twoFlowsFloorConfiguration, ONE_WORK_ITEM_COUNT));

    it("has every one of its lines on the floor", (): void => {
      expect(new Set(floorLayout.stations.map((station: StationLayout): string => station.lineKey))).toEqual(new Set(["a", "b", "c"]));
    });

    it("stands the second flow under the first", (): void => {
      expect(rowOf(floorLayout, "c")).toBeGreaterThan(rowOf(floorLayout, "b"));
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the sample floor of the example configuration", (): void => {
    const floorLayout: FloorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, sampleFloor as FloorSnapshot);

    it("lays every station of the configuration", (): void => {
      const SAMPLE_STEP_COUNT: number = 10;
      expect(floorLayout.stations).toHaveLength(SAMPLE_STEP_COUNT);
    });

    it("lays every work item of the snapshot", (): void => {
      const floorWorkItems: FloorWorkItem[] = (sampleFloor as FloorSnapshot).line_floors.flatMap((each: LineFloor): FloorWorkItem[] => each.station_floors.flatMap((s: StationFloor): FloorWorkItem[] => s.floor_work_items));
      expect(floorLayout.workItems).toHaveLength(floorWorkItems.length);
    });

    it("joins the three feeders of development by one merger", (): void => {
      expect(floorLayout.mergers).toHaveLength(1);
      // Technical requirements meet development head on; the two other feeders come in through corners.
      expect(floorLayout.mergers[0]!.inlets).toEqual([Side.North, Side.West, Side.South]);
      expect(floorLayout.junctions.map((junction: BeltJunctionLayout): BeltJunctionKind => junction.kind)).toEqual([BeltJunctionKind.Corner, BeltJunctionKind.Corner]);
    });

    it("lays a row per line", (): void => {
      expect(floorLayout.rows.map((row: RowLayout): string => row.lineKey)).toEqual(["functional", "technical", "bugs", "development"]);
    });

    it("lays the storage of development", (): void => {
      expect(floorLayout.storages.map((storage: StorageLayout): (string | boolean)[] => [storage.lineKey, storage.storageFloor.work_item_count > 0])).toEqual([["development", true]]);
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("puts every work item on its belt or in its station", (): void => {
      expectWorkItemsInPlace(floorLayout);
    });
  });

  describe("the storage of a line with feeders", (): void => {
    const fedFloorConfiguration: FloorConfiguration = floorConfigurationOf([feedingLine("spec", "dev"), feedingLine("ops", "dev"), withStorage(endingLine("dev", { stepCount: 2 }))]);
    const floorLayout: FloorLayout = layoutFloor(fedFloorConfiguration, snapshot(fedFloorConfiguration, ONE_WAITING_WORK_ITEM_COUNT));
    const storageLayout: StorageLayout = floorLayout.storages[0]!;

    it("is laid once, with its count", (): void => {
      expect(floorLayout.storages).toHaveLength(1);
      expect(storageLayout.lineKey).toBe("dev");
      expect(storageLayout.storageFloor.work_item_count).toBe(STORED_WORK_ITEM_COUNT);
    });

    it("stands right after the merger, on the row of the line", (): void => {
      const mergerLayout: MergerLayout = floorLayout.mergers.find((each: MergerLayout): boolean => each.intoLineKey === "dev")!;
      expect(storageLayout.rect.x).toBe(mergerLayout.rect.x + mergerLayout.rect.w);
      expect(storageLayout.rect.y + storageLayout.rect.h / 2).toBe(rowOf(floorLayout, "dev"));
    });

    it("stands right before the first belt of the line", (): void => {
      const intakeBeltLayout: BeltLayout = floorLayout.belts.find((belt: BeltLayout): boolean => belt.stepLabel === "dev::0")!;
      expect(intakeBeltLayout.rect.x).toBe(storageLayout.rect.x + storageLayout.rect.w);
    });

    it("keeps the parts of the floor apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("leaves every work item on its belt or in its station", (): void => {
      expectWorkItemsInPlace(floorLayout);
    });
  });

  it("gives each line that ends its own silo, holding what that line released and what its own rocket loads", (): void => {
    const WORK_ITEM_COUNT_RELEASED_BY_A: number = 2;
    const WORK_ITEM_COUNT_RELEASED_BY_B: number = 5;
    const twoLinesFloorConfiguration: FloorConfiguration = floorConfigurationOf([endingLine("a"), endingLine("b")]);
    const floorSnapshot: FloorSnapshot = snapshot(twoLinesFloorConfiguration, ONE_WORK_ITEM_COUNT);
    lineFloorOf(floorSnapshot, "a")!.released_work_item_count = WORK_ITEM_COUNT_RELEASED_BY_A;
    lineFloorOf(floorSnapshot, "b")!.released_work_item_count = WORK_ITEM_COUNT_RELEASED_BY_B;
    lineFloorOf(floorSnapshot, "b")!.silo = { ...silo, loading_rocket: null };
    const floorLayout: FloorLayout = layoutFloor(twoLinesFloorConfiguration, floorSnapshot);
    expect(floorLayout.silos.map((each: SiloLayout): (string | number | null)[] => [each.lineKey, each.releasedWorkItemCount, each.silo.loading_rocket?.work_item_count ?? null])).toEqual([
      ["a", WORK_ITEM_COUNT_RELEASED_BY_A, LOADING_WORK_ITEM_COUNT],
      ["b", WORK_ITEM_COUNT_RELEASED_BY_B, null],
    ]);
  });

  describe("the silo of a line that feeds another", (): void => {
    const chainFloorConfiguration: FloorConfiguration = floorConfigurationOf([withExits(feedingLine("spec", "dev", { stepCount: 2 }), { exitCount: 1 }), endingLine("dev")]);
    const floorSnapshot: FloorSnapshot = snapshot(chainFloorConfiguration, ONE_WAITING_WORK_ITEM_COUNT);
    const WORK_ITEM_COUNT_CLOSED_BY_SPEC: number = 4;
    lineFloorOf(floorSnapshot, "spec")!.silo = { ...silo, closed_work_item_count: WORK_ITEM_COUNT_CLOSED_BY_SPEC };
    const floorLayout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    const smallSiloLayout: SiloLayout = floorLayout.silos[0]!;

    it("is small, unlike the silo of a line that ends", (): void => {
      expect(floorLayout.silos.map((each: SiloLayout): (string | boolean)[] => [each.lineKey, each.small])).toEqual([
        ["spec", true],
        ["dev", false],
      ]);
      expect(smallSiloLayout.rect.w).toBeLessThan(floorLayout.silos[1]!.rect.w);
    });

    it("holds what its line released", (): void => {
      expect(smallSiloLayout.releasedWorkItemCount).toBe(WORK_ITEM_COUNT_CLOSED_BY_SPEC);
      expect(smallSiloLayout.silo.loading_rocket?.work_item_count).toBe(LOADING_WORK_ITEM_COUNT);
    });

    it("stands after the exit chests", (): void => {
      const chestLayout: ChestLayout = floorLayout.chests.find((chest: ChestLayout): boolean => chest.lineKey === "spec")!;
      expect(smallSiloLayout.rect.x).toBeGreaterThan(chestLayout.rect.x + chestLayout.rect.w);
    });

    it("stands beside the last station, below the belts of the row", (): void => {
      const lastStationLayout: StationLayout = stationsOf(floorLayout, "spec").at(-1)!;
      const rowLayout: RowLayout = floorLayout.rows.find((each: RowLayout): boolean => each.lineKey === "spec")!;
      expect(smallSiloLayout.rect.x).toBeGreaterThan(lastStationLayout.rect.x + lastStationLayout.rect.w);
      expect(smallSiloLayout.rect.x + smallSiloLayout.rect.w).toBeLessThanOrEqual(rowLayout.endX);
      expect(smallSiloLayout.rect.y).toBeGreaterThan(rowLayout.y);
    });

    it("keeps the parts of the floor apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the work items spilled by a line", (): void => {
    const chainFloorConfiguration: FloorConfiguration = floorConfigurationOf([withExits(feedingLine("spec", "dev"), { exitCount: 1 }), withStorage(endingLine("dev", { stepCount: 2 }))]);
    const floorSnapshot: FloorSnapshot = snapshot(chainFloorConfiguration, ONE_WAITING_WORK_ITEM_COUNT);
    const SPILLED_WORK_ITEM_COUNT: number = 2;
    lineFloorOf(floorSnapshot, "dev")!.spilled_work_items = strays(SPILLED_WORK_ITEM_COUNT);
    const floorLayout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    const spillLayout: SpillLayout = floorLayout.spills[0]!;
    const firstBeltLayout: BeltLayout = floorLayout.belts.find((belt: BeltLayout): boolean => belt.stepLabel === "dev::0")!;

    it("lie nowhere for a line that spilled none", (): void => {
      expect(floorLayout.spills.map((each: SpillLayout): (string | number)[] => [each.lineKey, each.workItems.length])).toEqual([["dev", SPILLED_WORK_ITEM_COUNT]]);
    });

    it("lie below the first belt of the line", (): void => {
      expect(spillLayout.rect.x).toBe(firstBeltLayout.rect.x);
      expect(spillLayout.rect.x + spillLayout.rect.w).toBeLessThanOrEqual(firstBeltLayout.rect.x + firstBeltLayout.rect.w);
      expect(spillLayout.rect.y).toBeGreaterThan(firstBeltLayout.rect.y + firstBeltLayout.rect.h);
    });

    it("stay clear of the other parts", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the parked tank of a line", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([withParkedTank(feedingLine("spec", "dev")), withParkedTank(withStorage(endingLine("dev", { stepCount: 2 })))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    const PARKED_WORK_ITEM_COUNT: number = 3;
    parkedTankFloor(floorSnapshot, "dev", "Stale").stray_work_items = strays(PARKED_WORK_ITEM_COUNT);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    it("is not laid for a line that parked nothing", (): void => {
      expect(floorLayout.parkedTanks.map((each: ParkedTankLayout): (string | number)[] => [each.lineKey, each.name, each.workItems.length])).toEqual([["dev", "Stale", PARKED_WORK_ITEM_COUNT]]);
    });

    it("stands under the storage of the line", (): void => {
      const tankRect: Rect = floorLayout.parkedTanks[0]!.rect;
      const storageRect: Rect = floorLayout.storages[0]!.rect;
      expect(tankRect.x).toBeGreaterThanOrEqual(storageRect.x);
      expect(tankRect.x + tankRect.w).toBeLessThanOrEqual(storageRect.x + storageRect.w);
      expect(tankRect.y).toBeGreaterThanOrEqual(storageRect.y + storageRect.h);
    });

    it("stays clear of the other parts", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("two parked tanks of a line", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([withTwoParkedTanks(withStorage(endingLine("dev", { stepCount: 2 })))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    const STALE_WORK_ITEM_COUNT: number = 1;
    const WAITING_WORK_ITEM_COUNT: number = 2;
    parkedTankFloor(floorSnapshot, "dev", "Stale").stray_work_items = strays(STALE_WORK_ITEM_COUNT);
    parkedTankFloor(floorSnapshot, "dev", "Waiting").stray_work_items = strays(WAITING_WORK_ITEM_COUNT);
    lineFloorOf(floorSnapshot, "dev")!.spilled_work_items = [stray()];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const [firstRect, secondRect]: Rect[] = floorLayout.parkedTanks.map((each: ParkedTankLayout): Rect => each.rect);
    const storageRect: Rect = floorLayout.storages[0]!.rect;

    it("keep their name and label, each in its own tone, holding their own work items", (): void => {
      const STALE_TONE: number = 0;
      const WAITING_TONE: number = 1;
      expect(floorLayout.parkedTanks.map((each: ParkedTankLayout): (string | number)[] => [each.name, each.label, each.tone, each.workItems.length])).toEqual([
        ["Stale", "dev::stale", STALE_TONE, STALE_WORK_ITEM_COUNT],
        ["Waiting", "dev::waiting", WAITING_TONE, WAITING_WORK_ITEM_COUNT],
      ]);
    });

    it("stand side by side", (): void => {
      expect(firstRect!.y).toBe(secondRect!.y);
      expect(secondRect!.x).toBeGreaterThanOrEqual(firstRect!.x + firstRect!.w);
    });

    it("stand under the storage of the line", (): void => {
      expect(firstRect!.x).toBeGreaterThanOrEqual(storageRect.x);
      expect(secondRect!.x + secondRect!.w).toBeLessThanOrEqual(storageRect.x + storageRect.w);
      expect(firstRect!.y).toBeGreaterThanOrEqual(storageRect.y + storageRect.h);
    });

    it("stay clear of the spilled work items", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  /** An ore patch of so many work items is as large as a patch gets. */
  const HUGE_ORE_WORK_ITEM_COUNT: number = 5000;

  describe("the ore patches", (): void => {
    const chainFloorConfiguration: FloorConfiguration = floorConfigurationOf([feedingLine("spec", "dev"), endingLine("dev", { stepCount: 2 })]);
    const floorSnapshot: FloorSnapshot = snapshot(chainFloorConfiguration, ONE_WAITING_WORK_ITEM_COUNT);
    const floorLayoutWithout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    floorSnapshot.ore_patches = [
      { name: "support", work_item_count: 193, ore_work_items: [] },
      { name: "No category", work_item_count: 120, ore_work_items: [] },
      { name: "prospection", work_item_count: 14, ore_work_items: [] },
      { name: "dag", work_item_count: 1, ore_work_items: [] },
      { name: "huge", work_item_count: HUGE_ORE_WORK_ITEM_COUNT, ore_work_items: [] },
    ];
    const floorLayout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    const [supportSide, noCategorySide, prospectionSide, dagSide, hugeSide]: number[] = floorLayout.ores.map((each: OreLayout): number => each.rect.w);

    it("come in the order of the snapshot", (): void => {
      expect(floorLayout.ores.map((each: OreLayout): string => each.patch.name)).toEqual(["support", "No category", "prospection", "dag", "huge"]);
    });

    it("are larger for a larger count", (): void => {
      expect(supportSide!).toBeGreaterThan(noCategorySide!);
      expect(noCategorySide!).toBeGreaterThan(prospectionSide!);
      expect(prospectionSide!).toBeGreaterThan(dagSide!);
    });

    it("stop growing at the width of the strip", (): void => {
      // The side stops growing, so a huge patch stays inside the strip.
      expect(hugeSide!).toBe(ORE_MAX_SIDE);
    });

    it("are squares left of every line", (): void => {
      for (const ore of floorLayout.ores) {
        expect(ore.rect.w).toBe(ore.rect.h);
        for (const row of floorLayout.rows) {
          expect(ore.rect.x + ore.rect.w, `ore ${ore.patch.name} left of line ${row.lineKey}`).toBeLessThan(row.startX);
        }
      }
    });

    it("move the lines right without squeezing them", (): void => {
      // The lines are moved right by the strip, not squeezed.
      expect(floorLayout.width).toBeGreaterThan(floorLayoutWithout.width);
      expect(floorLayout.rows[0]!.endX - floorLayout.rows[0]!.startX).toBe(floorLayoutWithout.rows[0]!.endX - floorLayoutWithout.rows[0]!.startX);
      expect(floorLayoutWithout.ores).toEqual([]);
    });

    it("keep the parts of the floor apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("leave every work item on its belt or in its station", (): void => {
      expectWorkItemsInPlace(floorLayout);
    });
  });

  describe("a line fed by four lines", (): void => {
    const fourFeedersFloorConfiguration: FloorConfiguration = floorConfigurationOf([
      feedingLine("a", "dev"),
      feedingLine("b", "dev"),
      feedingLine("c", "dev"),
      feedingLine("d", "dev"),
      endingLine("dev"),
    ]);
    const floorLayout: FloorLayout = layoutFloor(fourFeedersFloorConfiguration, snapshot(fourFeedersFloorConfiguration, ONE_WORK_ITEM_COUNT));

    it("takes the outer two in through corners and the middle two through tees", (): void => {
      expect(floorLayout.junctions.map((junction: BeltJunctionLayout): BeltJunctionKind => junction.kind).sort()).toEqual([BeltJunctionKind.Corner, BeltJunctionKind.Corner, BeltJunctionKind.Tee, BeltJunctionKind.Tee]);
    });

    it("joins a middle feeder that is not level with the merger through a side inlet, turned the way its collecting belt flows", (): void => {
      const teeBeltJunctionLayouts: BeltJunctionLayout[] = floorLayout.junctions.filter((junction: BeltJunctionLayout): boolean => junction.kind === BeltJunctionKind.Tee);
      for (const teeJunctionLayout of teeBeltJunctionLayouts) {
        const collectingBeltLayout: BeltLayout | undefined = floorLayout.belts.find((belt: BeltLayout): boolean => belt.flow !== Flow.East && contains(belt.rect, { x: teeJunctionLayout.rect.x + HALF_TILE, y: teeJunctionLayout.rect.y + HALF_TILE }));
        expect(collectingBeltLayout?.flow).toBe(teeJunctionLayout.turn);
      }
    });

    it("keeps its parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
    });
  });

  describe("a floor crowded with work items", (): void => {
    const CROWD_WORK_ITEM_COUNT: number = 300;
    const sampleConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;
    const crowdedFloorSnapshot: FloorSnapshot = stressSnapshot(sampleConfiguration, CROWD_WORK_ITEM_COUNT);
    const startMs: number = performance.now();
    const floorLayout: FloorLayout = layoutFloor(sampleConfiguration, crowdedFloorSnapshot);
    const layoutDurationMs: number = performance.now() - startMs;

    it("is laid out quickly", (): void => {
      const LONGEST_LAYOUT_MS: number = 50;
      expect(layoutDurationMs).toBeLessThan(LONGEST_LAYOUT_MS);
    });

    it("shows or counts every work item of its stations", (): void => {
      const overflowCount: number = floorLayout.belts.reduce((sum: number, belt: BeltLayout): number => sum + (belt.overflow?.count ?? 0), 0);
      const floorWorkItems: FloorWorkItem[] = crowdedFloorSnapshot.line_floors.flatMap((each: LineFloor): StationFloor[] => each.station_floors).flatMap((station: StationFloor): FloorWorkItem[] => station.floor_work_items);
      expect(floorLayout.workItems.length + overflowCount).toBe(floorWorkItems.length);
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("puts every shown work item on its belt or in its station", (): void => {
      expectWorkItemsInPlace(floorLayout);
    });
  });

  describe("a belt with more waiting work items than it has room for", (): void => {
    const WORK_ITEM_COUNT_OVER_A_BELT: number = 60;
    const singleLineFloorConfiguration: FloorConfiguration = floorConfigurationOf([endingLine("dev")]);
    const floorLayout: FloorLayout = layoutFloor(singleLineFloorConfiguration, snapshot(singleLineFloorConfiguration, WORK_ITEM_COUNT_OVER_A_BELT));
    const beltLayout: BeltLayout = floorLayout.belts.find((candidate: BeltLayout): boolean => candidate.stepLabel === "dev::0")!;

    it("shows a count instead of the work items that do not fit", (): void => {
      const workItemCountOnBelt: number = floorLayout.workItems.filter((placed: WorkItemLayout): boolean => placed.on === LinePart.Belt).length;
      expect(beltLayout.overflow).not.toBeNull();
      expect(workItemCountOnBelt + beltLayout.overflow!.count).toBe(WORK_ITEM_COUNT_OVER_A_BELT - STEP_PLACE_COUNT);
    });

    it("writes the count on the belt", (): void => {
      expect(contains(beltLayout.rect, beltLayout.overflow!.at)).toBe(true);
    });

    it("puts every shown work item on the belt or in the station", (): void => {
      expectWorkItemsInPlace(floorLayout);
    });
  });

  it("piles the oldest waiting work item nearest the station entrance", (): void => {
    const SEVERAL_WAITING_WORK_ITEM_COUNT: number = STEP_PLACE_COUNT + 4;
    const singleLineFloorConfiguration: FloorConfiguration = floorConfigurationOf([endingLine("dev")]);
    const floorSnapshot: FloorSnapshot = snapshot(singleLineFloorConfiguration, SEVERAL_WAITING_WORK_ITEM_COUNT);
    const floorLayout: FloorLayout = layoutFloor(singleLineFloorConfiguration, floorSnapshot);
    const waitingFloorWorkItems: FloorWorkItem[] = floorSnapshot.line_floors[0]!.station_floors[0]!.floor_work_items.filter((each: FloorWorkItem): boolean => each.work_item_place === WorkItemPlace.Waiting);
    const xOf = (id: number): number => floorLayout.workItems.find((placed: WorkItemLayout): boolean => placed.workItem.work_item_id === id)!.centre.x;
    expect(xOf(waitingFloorWorkItems[0]!.work_item_id)).toBeGreaterThan(xOf(waitingFloorWorkItems.at(-1)!.work_item_id));
  });

  const centreX = (rect: Rect): number => rect.x + rect.w / 2;
  const bottom = (rect: Rect): number => rect.y + rect.h;
  const right = (rect: Rect): number => rect.x + rect.w;
  const factoryLayoutOf = (floorLayout: FloorLayout, factoryKey: string): FactoryLayout => floorLayout.factories.find((each: FactoryLayout): boolean => each.factoryKey === factoryKey)!;
  const inside = (outer: Rect, inner: Rect): boolean => contains(outer, { x: inner.x, y: inner.y }) && contains(outer, { x: right(inner), y: bottom(inner) });
  /** Everything laid out for one line: its stations, belts, storage, platform or silo, parked tanks and spilled items. */
  const partsOf = (floorLayout: FloorLayout, lineKey: string): Rect[] =>
    [floorLayout.stations, floorLayout.belts, floorLayout.storages, floorLayout.silos, floorLayout.parkedTanks, floorLayout.spills]
      .flat()
      .filter((part: StorageLayout | StationLayout | SiloLayout | SpillLayout | BeltLayout): boolean => part.lineKey === lineKey)
      .map((part: StorageLayout | StationLayout | SiloLayout | SpillLayout | BeltLayout): Rect => part.rect);

  /** spec feeds dev (rockets); two columns flowing down in the group "From us"; one flowing up in the group "By e-mail"; two ore patches; parked and spilled work items. */
  function threeFactories(): FloorLayout {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      feedingLine("spec", "dev"),
      withParkedTank(withStorage(endingLine("dev", { stepCount: 3 }))),
      byTrain(withParkedTank(withStorage(endingLine("us", { stepCount: 2 }))), "From us"),
      byTrain(endingLine("them"), "From us"),
      byTrainUp(withStorage(endingLine("mail")), "By e-mail"),
    ]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.ore_patches = [
      { name: "mobile", work_item_count: 40, ore_work_items: [] },
      { name: "web", work_item_count: 10, ore_work_items: [] },
    ];
    for (const key of ["dev", "us", "mail"]) {
      lineFloorOf(floorSnapshot, key)!.spilled_work_items = [stray()];
    }
    parkedTankFloor(floorSnapshot, "dev", "Stale").stray_work_items = [stray()];
    parkedTankFloor(floorSnapshot, "us", "Stale").stray_work_items = [stray()];
    return layoutFloor(floorConfiguration, floorSnapshot);
  }

  describe("three factories", (): void => {
    const floorLayout: FloorLayout = threeFactories();

    it("come in the order of their zones, each under its configured name with the lines that name it", (): void => {
      expect(floorLayout.factories.map((each: FactoryLayout): (string | string[])[] => [each.factoryKey, each.name, each.lineKeys])).toEqual([
        ["Main", "Main", ["spec", "dev"]],
        ["From clients", "From clients", ["mail"]],
        ["From us", "From us", ["us", "them"]],
      ]);
    });

    it("hold every part of their lines", (): void => {
      for (const factoryLayout of floorLayout.factories) {
        for (const key of factoryLayout.lineKeys) {
          const partRects: Rect[] = partsOf(floorLayout, key);
          expect(partRects.length).toBeGreaterThan(0);
          for (const partRect of partRects) {
            expect(inside(factoryLayout.rect, partRect), `a part of ${key} is outside the factory ${factoryLayout.name}`).toBe(true);
          }
        }
      }
    });

    it("hold the ore in the factory the configuration names", (): void => {
      expect(floorLayout.ores).toHaveLength(2);
      for (const ore of floorLayout.ores) {
        expect(inside(factoryLayoutOf(floorLayout, "Main").rect, ore.rect)).toBe(true);
      }
    });

    it("keep their parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  it("stands the factories at least the base width of a corridor apart", (): void => {
    const rects: Rect[] = threeFactories().factories.map((each: FactoryLayout): Rect => each.rect);
    for (let firstIndex: number = 0; firstIndex < rects.length; firstIndex += 1) {
      for (let secondIndex: number = firstIndex + 1; secondIndex < rects.length; secondIndex += 1) {
        const acrossDistance: number = Math.max(rects[secondIndex]!.x - right(rects[firstIndex]!), rects[firstIndex]!.x - right(rects[secondIndex]!));
        const downDistance: number = Math.max(rects[secondIndex]!.y - bottom(rects[firstIndex]!), rects[firstIndex]!.y - bottom(rects[secondIndex]!));
        expect(Math.max(acrossDistance, downDistance)).toBeGreaterThanOrEqual(CORRIDOR_BASE_WIDTH);
      }
    }
  });

  describe("the places of three factories", (): void => {
    const floorLayout: FloorLayout = threeFactories();
    const [mainRect, clientsFactoryRect, usFactoryRect]: Rect[] = ["Main", "From clients", "From us"].map((factoryKey: string): Rect => factoryLayoutOf(floorLayout, factoryKey).rect);

    it("put the factories of zone column B right of the one in A", (): void => {
      expect(right(mainRect!)).toBeLessThan(clientsFactoryRect!.x);
      expect(right(mainRect!)).toBeLessThan(usFactoryRect!.x);
    });

    it("put the factory of zone row 1 above the one in row 2", (): void => {
      expect(clientsFactoryRect!.x).toBe(usFactoryRect!.x);
      expect(bottom(clientsFactoryRect!)).toBeLessThan(usFactoryRect!.y);
    });

    it("are inside the floor", (): void => {
      for (const factoryRect of [mainRect!, clientsFactoryRect!, usFactoryRect!]) {
        expect(inside({ x: 0, y: 0, w: floorLayout.width, h: floorLayout.height }, factoryRect)).toBe(true);
      }
    });
  });

  const onTrack = (trackLayout: TrackLayout, stopPoint: Point): boolean =>
    sidesOf(trackLayout).some(
      ({ fromPoint, toPoint }: TrackSide): boolean =>
        stopPoint.x >= Math.min(fromPoint.x, toPoint.x) && stopPoint.x <= Math.max(fromPoint.x, toPoint.x) && stopPoint.y >= Math.min(fromPoint.y, toPoint.y) && stopPoint.y <= Math.max(fromPoint.y, toPoint.y),
    );

  it("stops the trains of a track on its rails, once inside each of its two factories", (): void => {
    const floorLayout: FloorLayout = threeFactories();
    for (const track of floorLayout.tracks) {
      expect(track.stops.map((stop: TrackStop): string => stop.factoryKey)).toEqual(track.linkedFactoryKeys);
      for (const stop of track.stops) {
        expect(contains(factoryLayoutOf(floorLayout, stop.factoryKey).rect, stop.at)).toBe(true);
        expect(onTrack(track, stop.at)).toBe(true);
      }
    }
  });

  describe("the tracks between the factories", (): void => {
    const floorLayout: FloorLayout = threeFactories();
    const namedSolidRects: NamedRect[] = solidRects(floorLayout);

    it("run clear of everything laid for the lines", (): void => {
      for (const track of floorLayout.tracks) {
        for (const side of sidesOf(track)) {
          expect(namedSolidRects.filter((solidRect: NamedRect): boolean => overlaps(solidRect.rect, groundOf(side))).map((solidRect: NamedRect): string => solidRect.name)).toEqual([]);
        }
      }
    });

    it("have platforms inside a factory, clear of its lines, clear of the tracks", (): void => {
      expect(floorLayout.yardPlatforms.length).toBeGreaterThan(0);
      for (const yardPlatformLayout of floorLayout.yardPlatforms) {
        expect(inside(factoryLayoutOf(floorLayout, yardPlatformLayout.factoryKey).rect, yardPlatformLayout.rect)).toBe(true);
        expect(namedSolidRects.filter((solidRect: NamedRect): boolean => overlaps(solidRect.rect, yardPlatformLayout.rect)).map((solidRect: NamedRect): string => solidRect.name)).toEqual([]);
        for (const track of floorLayout.tracks) {
          expect(sidesOf(track).some((side: TrackSide): boolean => overlaps(groundOf(side), yardPlatformLayout.rect))).toBe(false);
        }
      }
    });
  });

  describe("two factories, when one of them has columns", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([endingLine("dev", { stepCount: 2 }), byTrain(endingLine("us"), "From us")]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));

    it("come in the order of their zones, the one in zone column B on the right", (): void => {
      expect(floorLayout.factories.map((each: FactoryLayout): string => each.factoryKey)).toEqual(["Main", "From us"]);
      expect(right(factoryLayoutOf(floorLayout, "Main").rect)).toBeLessThan(factoryLayoutOf(floorLayout, "From us").rect.x);
    });

    it("are linked by one track", (): void => {
      expect(floorLayout.tracks.map((track: TrackLayout): [string, string] => track.linkedFactoryKeys)).toEqual([["Main", "From us"]]);
    });

    it("keep their parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("one factory, when no line ships by train", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([feedingLine("spec", "dev"), endingLine("dev", { stepCount: 2 })]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));

    it("holds every line", (): void => {
      expect(floorLayout.factories.map((each: FactoryLayout): (string | string[])[] => [each.factoryKey, each.name, each.lineKeys])).toEqual([["Main", "Main", ["spec", "dev"]]]);
    });

    it("is laid without any track", (): void => {
      expect(floorLayout.tracks).toEqual([]);
      expect(floorLayout.yardPlatforms).toEqual([]);
    });

    it("holds everything laid for the lines", (): void => {
      for (const solidRect of solidRects(floorLayout)) {
        expect(inside(floorLayout.factories[0]!.rect, solidRect.rect), solidRect.name).toBe(true);
      }
    });
  });

  /** How far a column without exits, spills nor parked tanks reaches from its axis: half its platform, and on the right the warnings of its stations too. */
  const REACH_LEFT_OF_AXIS: number = 1.5;
  const REACH_RIGHT_OF_AXIS: number = 3;

  describe("a line that ships by train", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withStorage(endingLine("support", { stepCount: 2 })))]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const storageRect: Rect = floorLayout.storages[0]!.rect;
    const [firstRect, secondRect]: Rect[] = stationsOf(floorLayout, "support").map((station: StationLayout): Rect => station.rect);
    const platformSiloLayout: SiloLayout = floorLayout.silos[0]!;
    const beltLayouts: BeltLayout[] = floorLayout.belts.filter((belt: BeltLayout): boolean => belt.lineKey === "support");
    const axisX: number = centreX(storageRect);

    it("ends at the platform of a train", (): void => {
      expect(platformSiloLayout.vehicle).toBe(Shipping.Train);
      expect(platformSiloLayout.silo).toEqual(silo);
    });

    it("has belts flowing south only", (): void => {
      expect(beltLayouts.map((belt: BeltLayout): (string | null)[] => [belt.flow, belt.stepLabel])).toEqual([
        [Flow.South, "support::0"],
        [Flow.South, "support::1"],
        [Flow.South, null],
      ]);
    });

    it("stands on one vertical axis", (): void => {
      for (const rect of [firstRect!, secondRect!, platformSiloLayout.rect, ...beltLayouts.map((belt: BeltLayout): Rect => belt.rect)]) {
        expect(centreX(rect)).toBe(axisX);
      }
    });

    it("is recorded as a column flowing down, from its storage to its platform", (): void => {
      expect(floorLayout.columns).toEqual([
        { lineKey: "support", x: axisX, top: storageRect.y, bottom: bottom(platformSiloLayout.rect), left: axisX - REACH_LEFT_OF_AXIS, right: axisX + REACH_RIGHT_OF_AXIS, byEmail: false, flow: FactoryFlow.Down },
      ]);
    });

    it("runs across no row", (): void => {
      expect(floorLayout.rows).toEqual([]);
    });

    it("runs top to bottom, each belt reaching the station or the platform under it", (): void => {
      expect(beltLayouts[0]!.rect.y).toBe(bottom(storageRect));
      expect(firstRect!.y).toBe(bottom(beltLayouts[0]!.rect));
      expect(beltLayouts[1]!.rect.y).toBe(bottom(firstRect!));
      expect(secondRect!.y).toBe(bottom(beltLayouts[1]!.rect));
      expect(beltLayouts[2]!.rect.y).toBe(bottom(secondRect!));
      expect(platformSiloLayout.rect.y).toBe(bottom(beltLayouts[2]!.rect));
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  const THREE_WAITING_WORK_ITEM_COUNT: number = STEP_PLACE_COUNT + 3;

  describe("the waiting work items of a column", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(endingLine("support"))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration, THREE_WAITING_WORK_ITEM_COUNT);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const stationRect: Rect = stationsOf(floorLayout, "support")[0]!.rect;
    const beltRect: Rect = floorLayout.belts.find((each: BeltLayout): boolean => each.stepLabel === "support::0")!.rect;
    const waitingFloorWorkItems: FloorWorkItem[] = floorSnapshot.line_floors[0]!.station_floors[0]!.floor_work_items.filter((each: FloorWorkItem): boolean => each.work_item_place === WorkItemPlace.Waiting);
    const workItemLayoutOf = (id: number): WorkItemLayout => floorLayout.workItems.find((placed: WorkItemLayout): boolean => placed.workItem.work_item_id === id)!;
    const depths: number[] = waitingFloorWorkItems.map((each: FloorWorkItem): number => workItemLayoutOf(each.work_item_id).centre.y);

    it("are laid with the work items in work, each in its place", (): void => {
      expect(floorLayout.workItems).toHaveLength(THREE_WAITING_WORK_ITEM_COUNT);
      expectWorkItemsInPlace(floorLayout);
    });

    it("are piled on the belt above their station", (): void => {
      for (const waitingFloorWorkItem of waitingFloorWorkItems) {
        expect(workItemLayoutOf(waitingFloorWorkItem.work_item_id).on).toBe(LinePart.Belt);
        expect(workItemLayoutOf(waitingFloorWorkItem.work_item_id).centre.y).toBeLessThan(stationRect.y);
        expect(workItemLayoutOf(waitingFloorWorkItem.work_item_id).centre.y).toBeGreaterThan(beltRect.y);
      }
    });

    it("are piled with the oldest nearest the station", (): void => {
      // The oldest waiting item is the lowest: nearest the station's entrance.
      expect(Math.max(...depths)).toBe(depths[0]);
      expect(depths.at(-1)!).toBeLessThan(depths[0]!);
    });
  });

  describe("the work items spilled by a column", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withStorage(endingLine("support", { stepCount: 2 })))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    const SPILLED_WORK_ITEM_COUNT: number = 2;
    lineFloorOf(floorSnapshot, "support")!.spilled_work_items = strays(SPILLED_WORK_ITEM_COUNT);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const spillLayout: SpillLayout = floorLayout.spills[0]!;
    const firstBeltRect: Rect = floorLayout.belts.find((belt: BeltLayout): boolean => belt.stepLabel === "support::0")!.rect;

    it("lie beside its first belt", (): void => {
      expect([spillLayout.lineKey, spillLayout.workItems.length]).toEqual(["support", SPILLED_WORK_ITEM_COUNT]);
      expect(spillLayout.rect.x).toBeGreaterThanOrEqual(firstBeltRect.x + firstBeltRect.w);
      expect(spillLayout.rect.y).toBeGreaterThanOrEqual(firstBeltRect.y);
    });

    it("stay clear of the other parts", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the parked tank of a column", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      byTrain(withParkedTank(withStorage(endingLine("support", { stepCount: 2 })))),
      byTrain(withParkedTank(withStorage(endingLine("other", { stepCount: 2 })))),
    ]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    const PARKED_WORK_ITEM_COUNT: number = 2;
    parkedTankFloor(floorSnapshot, "support", "Stale").stray_work_items = strays(PARKED_WORK_ITEM_COUNT);
    lineFloorOf(floorSnapshot, "support")!.spilled_work_items = [stray()];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const tankRect: Rect = floorLayout.parkedTanks[0]!.rect;
    const [storageRect, nextStorageRect]: Rect[] = floorLayout.storages.map((each: StorageLayout): Rect => each.rect);

    it("is not laid for a column that parked nothing", (): void => {
      expect(floorLayout.parkedTanks.map((each: ParkedTankLayout): (string | number)[] => [each.lineKey, each.workItems.length])).toEqual([["support", PARKED_WORK_ITEM_COUNT]]);
    });

    it("stands beside its storage, level with it", (): void => {
      expect(tankRect.x).toBeGreaterThanOrEqual(storageRect!.x + storageRect!.w);
      expect(tankRect.y).toBeGreaterThanOrEqual(storageRect!.y);
      expect(bottom(tankRect)).toBeLessThanOrEqual(bottom(storageRect!));
    });

    it("pushes the next column further right", (): void => {
      expect(nextStorageRect!.x).toBeGreaterThanOrEqual(tankRect.x + tankRect.w);
    });

    it("stays clear of the other parts", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe.each([
    [FactoryFlow.Down, byTrain],
    [FactoryFlow.Up, byTrainUp],
  ])("two parked tanks of a column that flows %s", (_flow: ColumnFlow, column: typeof byTrain): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([column(withTwoParkedTanks(withStorage(endingLine("support", { stepCount: 2 })))), column(withStorage(endingLine("other", { stepCount: 2 })))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    parkedTankFloor(floorSnapshot, "support", "Stale").stray_work_items = [stray()];
    parkedTankFloor(floorSnapshot, "support", "Waiting").stray_work_items = [stray()];
    lineFloorOf(floorSnapshot, "support")!.spilled_work_items = [stray()];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const [firstRect, secondRect]: Rect[] = floorLayout.parkedTanks.map((each: ParkedTankLayout): Rect => each.rect);
    const [storageRect, nextStorageRect]: Rect[] = floorLayout.storages.map((each: StorageLayout): Rect => each.rect);

    it("keep their label with their tone", (): void => {
      const STALE_TONE: number = 0;
      const WAITING_TONE: number = 1;
      expect(floorLayout.parkedTanks.map((each: ParkedTankLayout): (string | number)[] => [each.label, each.tone])).toEqual([
        ["support::stale", STALE_TONE],
        ["support::waiting", WAITING_TONE],
      ]);
    });

    it("stand one above the other", (): void => {
      expect(secondRect!.x).toBe(firstRect!.x);
      expect(secondRect!.y).toBeGreaterThanOrEqual(bottom(firstRect!));
    });

    it("stand beside the storage, no taller than it", (): void => {
      expect(firstRect!.x).toBeGreaterThanOrEqual(storageRect!.x + storageRect!.w);
      expect(firstRect!.y).toBeGreaterThanOrEqual(storageRect!.y);
      expect(bottom(secondRect!)).toBeLessThanOrEqual(bottom(storageRect!));
    });

    it("push the next column further right", (): void => {
      expect(nextStorageRect!.x).toBeGreaterThanOrEqual(firstRect!.x + firstRect!.w);
    });

    it("stay clear of the other parts", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("a column with two parked tanks, the first holding nothing", (): void => {
    const loneTankFloorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withParkedTank(withStorage(endingLine("support", { stepCount: 2 }))))]);
    const loneFloorSnapshot: FloorSnapshot = snapshot(loneTankFloorConfiguration);
    parkedTankFloor(loneFloorSnapshot, "support", "Stale").stray_work_items = [stray()];
    const twoTanksFloorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withTwoParkedTanks(withStorage(endingLine("support", { stepCount: 2 }))))]);
    const twoFloorSnapshot: FloorSnapshot = snapshot(twoTanksFloorConfiguration);
    parkedTankFloor(twoFloorSnapshot, "support", "Waiting").stray_work_items = [stray()];
    const parkedTankLayouts: ParkedTankLayout[] = layoutFloor(twoTanksFloorConfiguration, twoFloorSnapshot).parkedTanks;

    it("draws no tank for the empty one, the other keeping its tone", (): void => {
      const WAITING_TONE: number = 1;
      expect(parkedTankLayouts.map((each: ParkedTankLayout): (string | number)[] => [each.label, each.tone])).toEqual([["support::waiting", WAITING_TONE]]);
    });

    it("stands the other where a lone tank stands", (): void => {
      expect(parkedTankLayouts[0]!.rect).toEqual(layoutFloor(loneTankFloorConfiguration, loneFloorSnapshot).parkedTanks[0]!.rect);
    });
  });

  describe("the parked tank of a column that flows up", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(withParkedTank(withStorage(endingLine("mail", { stepCount: 2 }))))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    parkedTankFloor(floorSnapshot, "mail", "Stale").stray_work_items = [stray()];
    lineFloorOf(floorSnapshot, "mail")!.spilled_work_items = [stray()];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    it("stands beside its storage, level with it, as on a column that flows down", (): void => {
      const tankRect: Rect = floorLayout.parkedTanks[0]!.rect;
      const storageRect: Rect = floorLayout.storages[0]!.rect;
      expect(tankRect.x).toBeGreaterThanOrEqual(storageRect.x + storageRect.w);
      expect(tankRect.y).toBeGreaterThanOrEqual(storageRect.y);
      expect(bottom(tankRect)).toBeLessThanOrEqual(bottom(storageRect));
    });

    it("stays clear of the other parts", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  interface ChestWithNameRoom {
    chestLayout: ChestLayout;
    /** The ground under the chest where the name of the exit is written. */
    nameRoomRect: Rect;
  }

  describe.each([FactoryFlow.Down, FactoryFlow.Up] as const)("the exit chests of a column that flows %s", (columnFlow: ColumnFlow): void => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.ColumnsWithExits];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const columnKeys: string[] = floorLayout.columns.filter((column: ColumnLayout): boolean => column.flow === columnFlow).map((column: ColumnLayout): string => column.lineKey);
    const chestLayouts: ChestLayout[] = floorLayout.chests.filter((chest: ChestLayout): boolean => columnKeys.includes(chest.lineKey));
    /** The ground under an exit chest where its name is written. */
    const nameRoomOf = ({ rect }: ChestLayout): Rect => ({ x: rect.x, y: bottom(rect), w: EXIT_NAME_WIDTH, h: EXIT_NAME_ROOM_HEIGHT });
    const chestsWithNameRoom: ChestWithNameRoom[] = chestLayouts.map((chestLayout: ChestLayout): ChestWithNameRoom => ({ chestLayout, nameRoomRect: nameRoomOf(chestLayout) }));
    const lastStationRectOf = (lineKey: string): Rect => stationsOf(floorLayout, lineKey).at(-1)!.rect;
    const platformRectOf = (lineKey: string): Rect => floorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === lineKey)!.rect;

    it("are one per exit, with its count", (): void => {
      const [firstExitCount, secondExitCount, thirdExitCount]: number[] = [0, 1, 2].map((exitIndex: number): number => FIRST_EXIT_WORK_ITEM_COUNT + exitIndex);
      expect(chestLayouts.map(({ lineKey, exitLabel, count }: ChestLayout): (string | number)[] => [lineKey, exitLabel, count])).toEqual([
        [`claims-${columnFlow}`, `claims-${columnFlow}::exit-0`, firstExitCount],
        [`claims-${columnFlow}`, `claims-${columnFlow}::exit-1`, secondExitCount],
        [`claims-${columnFlow}`, `claims-${columnFlow}::exit-2`, thirdExitCount],
        [`returns-${columnFlow}`, `returns-${columnFlow}::exit-0`, firstExitCount],
        [`returns-${columnFlow}`, `returns-${columnFlow}::exit-1`, secondExitCount],
        [`repairs-${columnFlow}`, `repairs-${columnFlow}::exit-0`, firstExitCount],
      ]);
    });

    it("stand beside the last belt of their column", (): void => {
      for (const { lineKey, rect } of chestLayouts) {
        const lastBeltRect: Rect = floorLayout.belts.find((belt: BeltLayout): boolean => belt.lineKey === lineKey && belt.stepLabel === null)!.rect;
        expect(rect.x).toBeGreaterThan(right(lastBeltRect));
        expect(rect.y).toBeGreaterThan(lastBeltRect.y);
        expect(bottom(rect)).toBeLessThan(bottom(lastBeltRect));
      }
    });

    it("keep the parts of the floor apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("have names that touch no part of the floor", (): void => {
      const namedSolidRects: NamedRect[] = solidRects(floorLayout);
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        expect(namedSolidRects.filter((solidRect: NamedRect): boolean => overlaps(solidRect.rect, nameRoomRect)).map((solidRect: NamedRect): string => solidRect.name), chestLayout.exitLabel).toEqual([]);
      }
    });

    it("have names that touch no other name of an exit", (): void => {
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        const touchedChests: ChestWithNameRoom[] = chestsWithNameRoom.filter((other: ChestWithNameRoom): boolean => other.chestLayout !== chestLayout && overlaps(other.nameRoomRect, nameRoomRect));
        expect(touchedChests.map((other: ChestWithNameRoom): string => other.chestLayout.exitLabel), chestLayout.exitLabel).toEqual([]);
      }
    });

    it("have names that stay inside their factory", (): void => {
      const factoryRect: Rect = factoryLayoutOf(floorLayout, columnFlow === FactoryFlow.Down ? "From us" : "From clients").rect;
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        expect(right(nameRoomRect), chestLayout.exitLabel).toBeLessThanOrEqual(right(factoryRect));
      }
    });

    it("have names that stay inside the frame of their group", (): void => {
      const groupRect: Rect = floorLayout.groups.find((group: GroupLayout): boolean => contains(group.rect, chestLayouts[0]!.rect))!.rect;
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom.filter((each: ChestWithNameRoom): boolean => !each.chestLayout.lineKey.startsWith("repairs"))) {
        expect(right(nameRoomRect), chestLayout.exitLabel).toBeLessThanOrEqual(right(groupRect));
      }
    });

    it("leave the texts of the last station their room, above it and below it", (): void => {
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        const stationRect: Rect = lastStationRectOf(chestLayout.lineKey);
        const distanceToStation: number = columnFlow === FactoryFlow.Down ? chestLayout.rect.y - bottom(stationRect) : stationRect.y - bottom(nameRoomRect);
        expect(distanceToStation, chestLayout.exitLabel).toBeGreaterThanOrEqual(STATION_NAME_ROOM_HEIGHT);
      }
    });

    it("leave the name of the platform its room", (): void => {
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        const platformRect: Rect = platformRectOf(chestLayout.lineKey);
        const distanceToPlatform: number = columnFlow === FactoryFlow.Down ? platformRect.y - bottom(nameRoomRect) : chestLayout.rect.y - bottom(platformRect);
        expect(distanceToPlatform, chestLayout.exitLabel).toBeGreaterThanOrEqual(PLATFORM_NAME_ROOM_HEIGHT);
      }
    });

    it("stay clear of the tracks with their names", (): void => {
      const trackGroundRects: Rect[] = floorLayout.tracks.flatMap((track: TrackLayout): Rect[] => sidesOf(track).map(groundOf));
      expect(trackGroundRects.length).toBeGreaterThan(0);
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        expect(trackGroundRects.some((groundRect: Rect): boolean => overlaps(groundRect, chestLayout.rect) || overlaps(groundRect, nameRoomRect)), chestLayout.exitLabel).toBe(false);
      }
    });
  });

  describe.each([FactoryFlow.Down, FactoryFlow.Up] as const)("a rocket column that flows %s, alone in its factory", (columnFlow: ColumnFlow): void => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = columnFlow === FactoryFlow.Down ? recordedFloors[RecordedFloorName.RocketColumnDownAlone] : recordedFloors[RecordedFloorName.RocketColumnUpAlone];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    it("ends at a large rocket silo", (): void => {
      expect(floorLayout.silos.map(({ vehicle, small }: SiloLayout): (boolean | Shipping)[] => [vehicle, small])).toEqual([[Shipping.Rocket, false]]);
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe.each([
    { columnFlow: FactoryFlow.Down, factoryKey: "From us" },
    { columnFlow: FactoryFlow.Up, factoryKey: "From clients" },
  ])("rocket and train columns side by side that flow $columnFlow", ({ factoryKey }: Pick<FactoryLayout, "factoryKey">): void => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketAndTrainColumns];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const { lineKeys }: FactoryLayout = factoryLayoutOf(floorLayout, factoryKey);
    const siloLayouts: SiloLayout[] = floorLayout.silos.filter(({ lineKey }: SiloLayout): boolean => lineKeys.includes(lineKey));

    it("end each at what its line ships by", (): void => {
      expect(siloLayouts.map(({ vehicle }: SiloLayout): Shipping => vehicle)).toEqual([Shipping.Train, Shipping.Rocket, Shipping.Train, Shipping.Rocket, Shipping.Rocket, Shipping.Rocket]);
    });

    it("end level", (): void => {
      expect(new Set(siloLayouts.map(({ rect }: SiloLayout): number => rect.y)).size).toBe(1);
    });

    it("have a wagon stop at the platforms only", (): void => {
      const { wagonStops }: TrackStop = floorLayout.tracks[0]!.stops.find((stop: TrackStop): boolean => stop.factoryKey === factoryKey)!;
      const platformSiloLayouts: SiloLayout[] = siloLayouts.filter(({ vehicle }: SiloLayout): boolean => vehicle === Shipping.Train);
      expect(wagonStops.map(({ centreX: wagonX }: WagonStop): number => wagonX)).toEqual(platformSiloLayouts.map(({ rect }: SiloLayout): number => centreX(rect)));
    });

    it("keep their parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("stay clear of the track", (): void => {
      expectClearOfTracks(floorLayout);
    });
  });

  describe("a factory of columns that all ship by rocket, linked to two others", (): void => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketColumnsLinked];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const factoryRect: Rect = factoryLayoutOf(floorLayout, "From clients").rect;
    const trackStops: TrackStop[] = floorLayout.tracks.flatMap((track: TrackLayout): [TrackStop, TrackStop] => track.stops).filter((stop: TrackStop): boolean => stop.factoryKey === "From clients");

    it("has a stop at half its width on each of its tracks", (): void => {
      expect(trackStops.map(({ at }: TrackStop): number => at.x)).toEqual([centreX(factoryRect), centreX(factoryRect)]);
    });

    it("has no wagon stop", (): void => {
      expect(trackStops.flatMap(({ wagonStops }: TrackStop): WagonStop[] => wagonStops)).toEqual([]);
    });

    it("keeps its parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("stays clear of the tracks", (): void => {
      expectClearOfTracks(floorLayout);
    });
  });

  describe("the columns of two groups", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      endingLine("dev", { stepCount: 3 }),
      byTrain(endingLine("a"), "By e-mail"),
      byTrain(endingLine("b", { stepCount: 2 }), "By e-mail"),
      byTrain(endingLine("c"), "From us"),
    ]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const [mailRect, oursRect]: Rect[] = floorLayout.groups.map((group: GroupLayout): Rect => group.rect);

    it("stand left to right in the order of the configuration", (): void => {
      expect(floorLayout.columns.map((column: ColumnLayout): string => column.lineKey)).toEqual(["a", "b", "c"]);
      const [leftColumnX, middleColumnX, rightColumnX]: number[] = floorLayout.columns.map((column: ColumnLayout): number => column.x);
      expect(leftColumnX!).toBeLessThan(middleColumnX!);
      expect(middleColumnX!).toBeLessThan(rightColumnX!);
    });

    it("stand under the name of their group", (): void => {
      expect(floorLayout.groups.map((group: GroupLayout): string => group.name)).toEqual(["By e-mail", "From us"]);
      const inside = (key: string, boxRect: Rect): boolean =>
        stationsOf(floorLayout, key).every((station: StationLayout): boolean => station.rect.x >= boxRect.x && station.rect.x + station.rect.w <= boxRect.x + boxRect.w);
      expect(inside("a", mailRect!) && inside("b", mailRect!)).toBe(true);
      expect(inside("c", oursRect!)).toBe(true);
    });

    it("leave a gap from one group to the next", (): void => {
      expect(oursRect!.x).toBeGreaterThan(mailRect!.x + mailRect!.w);
    });

    it("keep their parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the platforms of one factory", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      endingLine("dev", { stepCount: 3 }),
      byTrain(endingLine("a"), "By e-mail"),
      byTrain(endingLine("b", { stepCount: 3 }), "By e-mail"),
      byTrain(endingLine("c", { stepCount: 2 }), "From us"),
    ]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const platformOf = (key: string): Rect => floorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === key)!.rect;
    const platformRects: Rect[] = ["a", "b", "c"].map(platformOf);
    const trackLayout: TrackLayout = floorLayout.tracks[0]!;
    const [, stationTrackStop]: [TrackStop, TrackStop] = trackLayout.stops;
    const factoryRect: Rect = factoryLayoutOf(floorLayout, "From us").rect;

    it("are level, whatever the number of steps", (): void => {
      expect(new Set(platformRects.map((platform: Rect): number => platform.y)).size).toBe(1);
    });

    it("have a wagon stop under each, loaded with what the train carries", (): void => {
      expect(stationTrackStop.wagonStops).toEqual(platformRects.map((platformRect: Rect): WagonStop => ({ centreX: centreX(platformRect), loadedWorkItemCount: LOADING_WORK_ITEM_COUNT })));
    });

    it("stand above the track, inside the wall", (): void => {
      expect(stationTrackStop.at.y).toBeGreaterThan(bottom(platformRects[0]!));
      expect(stationTrackStop.at.y).toBeLessThan(bottom(factoryRect));
    });

    it("stand along a track that crosses the whole factory", (): void => {
      const stationSide: TrackSide = sidesOf(trackLayout).find(({ fromPoint, toPoint }: TrackSide): boolean => fromPoint.y === stationTrackStop.at.y && toPoint.y === stationTrackStop.at.y)!;
      expect(Math.min(stationSide.fromPoint.x, stationSide.toPoint.x)).toBeLessThan(factoryRect.x);
      expect(Math.max(stationSide.fromPoint.x, stationSide.toPoint.x)).toBeGreaterThan(right(factoryRect));
    });

    it("are not given to a line that ships by rocket", (): void => {
      expect(floorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === "dev")!.vehicle).toBe(Shipping.Rocket);
    });
  });

  describe("columns configured before the other lines", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(endingLine("support")), feedingLine("spec", "dev"), endingLine("dev", { stepCount: 2 })]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.ore_patches = [
      { name: "mobile", work_item_count: HUGE_ORE_WORK_ITEM_COUNT, ore_work_items: [] },
      { name: "web", work_item_count: HUGE_ORE_WORK_ITEM_COUNT, ore_work_items: [] },
      { name: "ops", work_item_count: HUGE_ORE_WORK_ITEM_COUNT, ore_work_items: [] },
      { name: "docs", work_item_count: HUGE_ORE_WORK_ITEM_COUNT, ore_work_items: [] },
    ];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const columnLayout: ColumnLayout = floorLayout.columns[0]!;
    const mainRect: Rect = factoryLayoutOf(floorLayout, "Main").rect;

    it("stand right of the factory in zone column A", (): void => {
      expect(columnLayout.x).toBeGreaterThan(right(mainRect));
    });

    it("leave the ore in the factory the configuration names", (): void => {
      for (const ore of floorLayout.ores) {
        expect(contains(mainRect, { x: ore.rect.x, y: ore.rect.y }) && contains(mainRect, { x: right(ore.rect), y: bottom(ore.rect) })).toBe(true);
      }
    });

    it("end at a platform touching their last belt, lengthened to reach the track", (): void => {
      const lastBeltRect: Rect = floorLayout.belts.filter((belt: BeltLayout): boolean => belt.lineKey === "support").at(-1)!.rect;
      expect(floorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === "support")!.rect.y).toBe(bottom(lastBeltRect));
    });

    it("keep their parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("a column that flows up", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(withStorage(endingLine("mail", { stepCount: 2 })))]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const storageRect: Rect = floorLayout.storages[0]!.rect;
    const [firstRect, secondRect]: Rect[] = stationsOf(floorLayout, "mail").map((station: StationLayout): Rect => station.rect);
    const platformSiloLayout: SiloLayout = floorLayout.silos[0]!;
    const beltOf = (stepLabel: string | null): BeltLayout => floorLayout.belts.find((belt: BeltLayout): boolean => belt.lineKey === "mail" && belt.stepLabel === stepLabel)!;
    const beltLayouts: BeltLayout[] = [beltOf("mail::0"), beltOf("mail::1"), beltOf(null)];
    const axisX: number = centreX(storageRect);

    it("ends at the platform of a train", (): void => {
      expect(platformSiloLayout.vehicle).toBe(Shipping.Train);
    });

    it("has belts flowing north only", (): void => {
      expect(beltLayouts.map((belt: BeltLayout): Flow => belt.flow)).toEqual([Flow.North, Flow.North, Flow.North]);
    });

    it("stands on one vertical axis", (): void => {
      for (const rect of [firstRect!, secondRect!, platformSiloLayout.rect, ...beltLayouts.map((belt: BeltLayout): Rect => belt.rect)]) {
        expect(centreX(rect)).toBe(axisX);
      }
    });

    it("is recorded as a column flowing up, from its platform to its storage", (): void => {
      expect(floorLayout.columns).toEqual([
        { lineKey: "mail", x: axisX, top: platformSiloLayout.rect.y, bottom: bottom(storageRect), left: axisX - REACH_LEFT_OF_AXIS, right: axisX + REACH_RIGHT_OF_AXIS, byEmail: false, flow: FactoryFlow.Up },
      ]);
    });

    it("runs bottom to top, each belt reaching the station or the platform above it", (): void => {
      expect(bottom(beltLayouts[0]!.rect)).toBe(storageRect.y);
      expect(bottom(firstRect!)).toBe(beltLayouts[0]!.rect.y);
      expect(bottom(beltLayouts[1]!.rect)).toBe(firstRect!.y);
      expect(bottom(secondRect!)).toBe(beltLayouts[1]!.rect.y);
      expect(bottom(beltLayouts[2]!.rect)).toBe(secondRect!.y);
      expect(bottom(platformSiloLayout.rect)).toBe(beltLayouts[2]!.rect.y);
    });

    it("keeps its parts apart inside the floor", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the waiting work items of a column that flows up", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(endingLine("mail"))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration, THREE_WAITING_WORK_ITEM_COUNT);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const stationRect: Rect = stationsOf(floorLayout, "mail")[0]!.rect;
    const beltRect: Rect = floorLayout.belts.find((each: BeltLayout): boolean => each.stepLabel === "mail::0")!.rect;
    const waitingFloorWorkItems: FloorWorkItem[] = floorSnapshot.line_floors[0]!.station_floors[0]!.floor_work_items.filter((each: FloorWorkItem): boolean => each.work_item_place === WorkItemPlace.Waiting);
    const workItemLayoutOf = (id: number): WorkItemLayout => floorLayout.workItems.find((placed: WorkItemLayout): boolean => placed.workItem.work_item_id === id)!;
    const depths: number[] = waitingFloorWorkItems.map((each: FloorWorkItem): number => workItemLayoutOf(each.work_item_id).centre.y);

    it("are laid with the work items in work, each in its place", (): void => {
      expect(floorLayout.workItems).toHaveLength(THREE_WAITING_WORK_ITEM_COUNT);
      expectWorkItemsInPlace(floorLayout);
    });

    it("are piled on the belt under their station", (): void => {
      for (const depth of depths) {
        expect(depth).toBeGreaterThan(bottom(stationRect));
        expect(depth).toBeLessThan(bottom(beltRect));
      }
    });

    it("are piled with the oldest nearest the station", (): void => {
      // The oldest waiting item is the highest: nearest the station's entrance.
      expect(Math.min(...depths)).toBe(depths[0]);
      expect(depths.at(-1)!).toBeGreaterThan(depths[0]!);
    });
  });

  describe("the work items spilled by a column that flows up", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(withStorage(endingLine("mail", { stepCount: 2 })))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    const SPILLED_WORK_ITEM_COUNT: number = 2;
    lineFloorOf(floorSnapshot, "mail")!.spilled_work_items = strays(SPILLED_WORK_ITEM_COUNT);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const spillLayout: SpillLayout = floorLayout.spills[0]!;
    const firstBeltRect: Rect = floorLayout.belts.find((belt: BeltLayout): boolean => belt.stepLabel === "mail::0")!.rect;

    it("lie beside its first belt, not past its end", (): void => {
      expect([spillLayout.lineKey, spillLayout.workItems.length]).toEqual(["mail", SPILLED_WORK_ITEM_COUNT]);
      expect(spillLayout.rect.x).toBeGreaterThanOrEqual(firstBeltRect.x + firstBeltRect.w);
      expect(spillLayout.rect.y).toBeGreaterThanOrEqual(firstBeltRect.y);
      expect(bottom(spillLayout.rect)).toBeLessThanOrEqual(bottom(firstBeltRect));
    });

    it("stay clear of the other parts", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("columns that flow up beside columns that flow down", (): void => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(endingLine("us", { stepCount: 2 }), "From us"), endingLine("dev", { stepCount: 3 }), byTrainUp(endingLine("mail"), "By e-mail")]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.ore_patches = [
      { name: "mobile", work_item_count: HUGE_ORE_WORK_ITEM_COUNT, ore_work_items: [] },
      { name: "web", work_item_count: HUGE_ORE_WORK_ITEM_COUNT, ore_work_items: [] },
    ];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const columnOf = (key: string): ColumnLayout => floorLayout.columns.find((column: ColumnLayout): boolean => column.lineKey === key)!;
    const platformOf = (key: string): Rect => floorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === key)!.rect;
    const stopsIn = (factoryKey: string): TrackStop[] => floorLayout.tracks.flatMap((track: TrackLayout): [TrackStop, TrackStop] => track.stops).filter((stop: TrackStop): boolean => stop.factoryKey === factoryKey);

    it("stand above the ones that flow down", (): void => {
      expect(columnOf("mail").bottom).toBeLessThan(columnOf("us").top);
    });

    it("stand right of the factory in zone column A like them", (): void => {
      for (const key of ["mail", "us"]) {
        expect(columnOf(key).x).toBeGreaterThan(right(factoryLayoutOf(floorLayout, "Main").rect));
      }
    });

    it("keep their own group", (): void => {
      expect(floorLayout.groups.map((group: GroupLayout): string => group.name).sort()).toEqual(["By e-mail", "From us"]);
    });

    it("have a track above their platforms for each factory next to theirs in the chain, one beside the other", (): void => {
      const trackYs: number[] = stopsIn("From clients").map(({ at }: TrackStop): number => at.y).sort((one: number, other: number): number => one - other);
      expect(trackYs).toHaveLength(2);
      expect(trackYs[1]! - trackYs[0]!).toBe(TRACK_PITCH);
      expect(trackYs[1]! + RAIL_WIDTH / 2).toBeLessThanOrEqual(platformOf("mail").y);
    });

    it("leave the track of the other factory under the platforms of the columns flowing down", (): void => {
      for (const { at } of stopsIn("From us")) {
        expect(at.y - RAIL_WIDTH / 2).toBeGreaterThanOrEqual(bottom(platformOf("us")));
      }
    });

    it("have a wagon stop at each platform on every track of their factory", (): void => {
      expect(stopsIn("From clients").map(({ wagonStops }: TrackStop): number[] => wagonStops.map((wagonStop: WagonStop): number => wagonStop.centreX))).toEqual([[centreX(platformOf("mail"))], [centreX(platformOf("mail"))]]);
    });

    it("keep their parts apart", (): void => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });
});
