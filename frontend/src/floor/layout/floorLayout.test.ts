import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorWorkItem } from "../../api/generated/FloorWorkItem";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { LineFloor } from "../../api/generated/LineFloor";
import type { ParkedTank } from "../../api/generated/ParkedTank";
import type { Line } from "../../api/generated/Line";
import type { Silo } from "../../api/generated/Silo";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { StrayWorkItem } from "../../api/generated/StrayWorkItem";
import { AgeTone } from "../../api/servedList/AgeTone";
import { BeltState } from "../../api/servedList/BeltState";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { FeatureSourceKind } from "../../api/servedList/FeatureSourceKind";
import { LineDestinationKind } from "../../api/servedList/LineDestinationKind";
import { Shipping } from "../../api/servedList/Shipping";
import { StationState } from "../../api/servedList/StationState";
import { WorkItemDeadlineStatus } from "../../api/servedList/WorkItemDeadlineStatus";
import { WorkItemPlace } from "../../api/servedList/WorkItemPlace";
import { BeltJunctionKind } from "./BeltJunctionKind";
import type { FactoryLayout } from "./factory/factoryLayout";
import type { BeltJunctionLayout, MergerLayout } from "./feederLayout";
import type { FloorConfigurationWithSnapshot } from "./fixtures/madeUpFloor";
import { RecordedFloorName } from "./fixtures/RecordedFloorName";
import sampleFloorConfiguration from "./fixtures/sampleFloorConfiguration.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { recordedFloors } from "./fixtures/recordedFloors";
import { stressSnapshot } from "./fixtures/stressSnapshot";
import { type FloorLayout, layoutFloor } from "./floorLayout";
import { Flow } from "./line/Flow";
import type { BeltLayout, ChestLayout, ColumnLayout, ParkedTankLayout, RowLayout, SiloLayout, SpillLayout, StationLayout, StorageLayout, WorkItemLayout } from "./line/lineLayout";
import { CORRIDOR_BASE_WIDTH, EXIT_NAME_ROOM_HEIGHT, EXIT_NAME_WIDTH, PLATFORM_NAME_ROOM_HEIGHT, RAIL_WIDTH, STATION_NAME_ROOM_HEIGHT, TRACK_PITCH } from "./floorMeasures";
import { groundOf } from "./fixtures/trackSides";
import { LinePart } from "./line/LinePart";
import { Side } from "./Side";
import type { TrackLayout, TrackStop } from "./track/trackLayout";
import { type TrackSide, sidesOf } from "./track/trackSide";
import { contains, overlaps, type Point, type Rect } from "./geometry";

const MAIN_FACTORY: Factory = { name: "Main", zone: { column_number: 1, row_number: 1 }, flows: FactoryFlow.Right };
/** Holds the columns flowing up. */
const CLIENTS_FACTORY: Factory = { name: "From clients", zone: { column_number: 2, row_number: 1 }, flows: FactoryFlow.Up };
/** Holds the columns flowing down. */
const OWN_FACTORY: Factory = { name: "From us", zone: { column_number: 2, row_number: 2 }, flows: FactoryFlow.Down };

function line(key: string, stepCount: number, lineDestination: Line["destination"]): Line {
  return {
    key,
    name: `Line ${key}`,
    factory_name: MAIN_FACTORY.name,
    steps: Array.from({ length: stepCount }, (_, index) => ({
      name: `Step ${index}`,
      label: `${key}::${index}`,
      places: 2,
      expected_days: 2,
      requires: [],
    })),
    exits: [],
    storage: null,
    category: null,
    only: null,
    ships_by: Shipping.Rocket,
    group: null,
    parked: [],
    destination: lineDestination,
  };
}

function byTrain(line: Line, group: string | null = null): Line {
  return { ...line, factory_name: OWN_FACTORY.name, ships_by: Shipping.Train, group };
}

function byTrainUp(line: Line, group: string | null = null): Line {
  return { ...byTrain(line, group), factory_name: CLIENTS_FACTORY.name };
}

function withExits(line: Line, exitCount: number): Line {
  return { ...line, exits: Array.from({ length: exitCount }, (_, index) => ({ name: `Exit ${index}`, label: `${line.key}::exit-${index}` })) };
}

/** The line with one parked tank (`Stale`) or two (then `Waiting`). */
function withParked(line: Line, tankCount: 1 | 2 = 1): Line {
  const parked: ParkedTank[] = [
    { name: "Stale", label: `${line.key}::stale` },
    { name: "Waiting", label: `${line.key}::waiting` },
  ];
  return { ...line, parked: parked.slice(0, tankCount) };
}

function withStorage(line: Line, capacity: number | null = 20): Line {
  return { ...line, storage: { name: "Backlog", label: `${line.key}::backlog`, capacity, priority_prefix: "priority::" } };
}

const feeds = (target: string): Line["destination"] => ({ kind: LineDestinationKind.Feeds, line: target });
const endsLineDestination: Line["destination"] = { kind: LineDestinationKind.EndsAt, state: "released" };

function floorConfigurationOf(lines: Line[]): FloorConfiguration {
  const factories: Factory[] = [MAIN_FACTORY, CLIENTS_FACTORY, OWN_FACTORY].filter((factory) => lines.some((line) => line.factory_name === factory.name));
  return { gitlab: { groups: [], projects: [] }, feature_source: { kind: FeatureSourceKind.Epic }, factories, lines, checks: [], clients: [],
    ore_factory_name: factories.includes(MAIN_FACTORY) ? MAIN_FACTORY.name : null };
}

let nextId: number = 1;
function newFloorWorkItem(workItemPlace: WorkItemPlace): FloorWorkItem {
  nextId += 1;
  return {
    work_item_id: nextId,
    iid: nextId,
    project_path: "group/project",
    title: `Item ${nextId}`,
    web_url: "https://gitlab.example/item",
    assignees: [],
    feature_ids: [],
    client_key: null,
    days_in_step: 1,
    expected_days: 2,
    age_tone: AgeTone.Within,
    work_item_deadline_status: WorkItemDeadlineStatus.NoDeadline,
    work_item_warnings: [],
    work_item_place: workItemPlace,
    work_item_merge_requests: [],
  };
}

/** The silo of every line: a rocket loading 2 of its 7 closed items, and one launch of 5. */
const silo: Silo = {
  loading_rocket: { title: "", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: 2 },
  loading_rocket_work_items: [],
  launched_rockets: [{ title: "", start_date: "2026-10-25", due_date: "2026-11-21", work_item_count: 5 }],
  closed_work_item_count: 7,
};

/** A snapshot with `held` items at every station (two in work, the rest waiting). */
function snapshot(floorConfiguration: FloorConfiguration, held: (label: string) => number = () => 0): FloorSnapshot {
  return {
    line_floors: floorConfiguration.lines.map((line) => ({
      key: line.key,
      station_floors: line.steps.map((step): StationFloor => {
        const count: number = held(step.label);
        return {
          step_label: step.label,
          station_state: count === 0 ? StationState.Starved : StationState.Running,
          belt_state: BeltState.Moving,
          floor_work_items: Array.from({ length: count }, (_, index) => newFloorWorkItem(index < step.places ? WorkItemPlace.InWork : WorkItemPlace.Waiting)),
          work_item_count_lacking_requirement: 0,
        };
      }),
      exit_counts: line.exits.map((exit) => ({ label: exit.label, work_item_count: 3 })),
      released_work_item_count: line.destination.kind === LineDestinationKind.EndsAt ? 7 : 0,
      silo,
      spilled_work_items: [],
      parked_tank_floors: line.parked.map((tank) => ({ ...tank, stray_work_items: [] })),
      storage_floor: line.storage
        ? { name: line.storage.name, label: line.storage.label, capacity: line.storage.capacity, work_item_count: 5, overflowing: false, stored_work_items: [] }
        : null,
    })),
    feature_progresses: [],
    released_work_item_count: 7,
    open_work_item_count: 0,
    parked_work_item_count: 0,
    off_floor_work_item_count: 0,
    ore_patches: [],
  };
}

/** The ground a part of the floor takes, with the name of the part for the message of a failed test. */
interface NamedRect {
  name: string;
  rect: Rect;
}

function solidRects(floorLayout: FloorLayout): NamedRect[] {
  return [
    ...floorLayout.stations.map((station) => ({ name: `station ${station.step.label}`, rect: station.rect })),
    ...floorLayout.belts.map((belt, index) => ({ name: `belt ${index} of ${belt.lineKey}`, rect: belt.rect })),
    ...floorLayout.mergers.map((merger) => ({ name: `merger into ${merger.intoLineKey}`, rect: merger.rect })),
    ...floorLayout.chests.map((chest) => ({ name: `chest ${chest.label} of ${chest.lineKey}`, rect: chest.rect })),
    ...floorLayout.silos.map((each) => ({ name: `silo of ${each.lineKey}`, rect: each.rect })),
    ...floorLayout.spills.map((each) => ({ name: `spill of ${each.lineKey}`, rect: each.rect })),
    ...floorLayout.parkedTanks.map((each) => ({ name: `parked tank of ${each.lineKey}`, rect: each.rect })),
    ...floorLayout.ores.map((each) => ({ name: `ore ${each.patch.name}`, rect: each.rect })),
    ...floorLayout.storages.map((storage) => ({ name: `storage of ${storage.lineKey}`, rect: storage.rect })),
    ...floorLayout.junctions
      .filter((junction) => junction.kind === BeltJunctionKind.Corner)
      .map((junction) => ({ name: `corner into ${junction.lineKey}`, rect: junction.rect })),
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
  const trackGroundRects: Rect[] = floorLayout.tracks.flatMap((track) => sidesOf(track).map(groundOf));
  expect(trackGroundRects.length).toBeGreaterThan(0);
  const solidsOnTracks: NamedRect[] = solidRects(floorLayout).filter(({ rect }) => trackGroundRects.some((groundRect) => overlaps(groundRect, rect)));
  expect(solidsOnTracks.map(({ name }) => name)).toEqual([]);
}

/** Every item sits on the belt before its station or inside its station. */
function expectWorkItemsInPlace(floorLayout: FloorLayout): void {
  for (const workItemLayout of floorLayout.workItems) {
    const stationLayout: StationLayout = floorLayout.stations.find((candidate) => candidate.step.label === workItemLayout.stepLabel)!;
    const beltLayout: BeltLayout = floorLayout.belts.find((candidate) => candidate.stepLabel === workItemLayout.stepLabel)!;
    const homeRect: Rect = workItemLayout.on === LinePart.Station ? stationLayout.rect : beltLayout.rect;
    expect(contains(homeRect, workItemLayout.centre), `item ${workItemLayout.workItem.iid} on ${workItemLayout.on} of ${workItemLayout.stepLabel}`).toBe(true);
  }
}

function stationsOf(floorLayout: FloorLayout, lineKey: string): StationLayout[] {
  return floorLayout.stations.filter((station) => station.lineKey === lineKey);
}

function rowOf(floorLayout: FloorLayout, lineKey: string): number {
  const stationLayout: StationLayout = stationsOf(floorLayout, lineKey)[0]!;
  return stationLayout.rect.y + stationLayout.rect.h / 2;
}

describe("layoutFloor", () => {
  describe("a single line that ends", () => {
    const singleLineFloorConfiguration: FloorConfiguration = floorConfigurationOf([line("dev", 3, endsLineDestination)]);
    const floorLayout: FloorLayout = layoutFloor(singleLineFloorConfiguration, snapshot(singleLineFloorConfiguration, () => 3));
    const stationLayouts: StationLayout[] = stationsOf(floorLayout, "dev");
    const endSiloLayout: SiloLayout = floorLayout.silos[0]!;

    it("places its stations from left to right", () => {
      expect(stationLayouts.map((station) => station.step.label)).toEqual(["dev::0", "dev::1", "dev::2"]);
      for (let index: number = 1; index < stationLayouts.length; index += 1) {
        expect(stationLayouts[index]!.rect.x).toBeGreaterThan(stationLayouts[index - 1]!.rect.x + stationLayouts[index - 1]!.rect.w);
      }
    });

    it("ends each belt at its station", () => {
      for (const stationLayout of stationLayouts) {
        const beltLayout: BeltLayout = floorLayout.belts.find((candidate) => candidate.stepLabel === stationLayout.step.label)!;
        expect(beltLayout.rect.x + beltLayout.rect.w).toBe(stationLayout.rect.x);
      }
    });

    it("is laid without any merger", () => {
      expect(floorLayout.mergers).toEqual([]);
    });

    it("gives the line one silo with what it released", () => {
      expect(floorLayout.silos).toHaveLength(1);
      expect(endSiloLayout.lineKey).toBe("dev");
      expect(endSiloLayout.label).toBe("released");
      expect(endSiloLayout.released).toBe(7);
      expect(endSiloLayout.silo).toEqual(silo);
    });

    it("stands the silo after the last station", () => {
      expect(endSiloLayout.rect.x).toBeGreaterThan(stationLayouts[2]!.rect.x + stationLayouts[2]!.rect.w);
    });

    it("keeps its parts apart inside the floor", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
      expectWorkItemsInPlace(floorLayout);
    });
  });

  describe("three levels of feeders", () => {
    // spec -> design -> dev, ops -> dev, idea -> spec; dev ends.
    const deepFloorConfiguration: FloorConfiguration = floorConfigurationOf([
      line("idea", 1, feeds("spec")),
      withExits(line("spec", 2, feeds("design")), 1),
      line("design", 2, feeds("dev")),
      withExits(line("ops", 1, feeds("dev")), 2),
      line("dev", 3, endsLineDestination),
    ]);
    const floorLayout: FloorLayout = layoutFloor(deepFloorConfiguration, snapshot(deepFloorConfiguration, () => 4));
    const leftOf = (lineKey: string): number => Math.min(...stationsOf(floorLayout, lineKey).map((station) => station.rect.x));
    const rightOf = (lineKey: string): number =>
      Math.max(...stationsOf(floorLayout, lineKey).map((station) => station.rect.x + station.rect.w));
    const developmentMergerLayout: MergerLayout = floorLayout.mergers.find((merger) => merger.intoLineKey === "dev")!;

    it("stacks each feeder to the left of the line it feeds", () => {
      expect(rightOf("idea")).toBeLessThan(leftOf("spec"));
      expect(rightOf("spec")).toBeLessThan(leftOf("design"));
      expect(rightOf("design")).toBeLessThan(leftOf("dev"));
      expect(rightOf("ops")).toBeLessThan(leftOf("dev"));
    });

    it("joins the feeders of each line by a merger", () => {
      expect(floorLayout.mergers.map((merger) => merger.intoLineKey).sort()).toEqual(["design", "dev", "spec"]);
    });

    it("puts the merger on the row of the fed line, right before its first belt", () => {
      expect(developmentMergerLayout.rect.y + developmentMergerLayout.rect.h / 2).toBe(rowOf(floorLayout, "dev"));
      const devIntakeBeltLayout: BeltLayout = floorLayout.belts.find((belt) => belt.stepLabel === "dev::0")!;
      expect(devIntakeBeltLayout.rect.x).toBe(developmentMergerLayout.rect.x + developmentMergerLayout.rect.w);
    });

    it("puts the fed line between the rows of its feeders", () => {
      // The feeders of dev are in different rows, dev sits between them.
      expect(rowOf(floorLayout, "design")).toBeLessThan(rowOf(floorLayout, "ops"));
      expect(rowOf(floorLayout, "dev")).toBeGreaterThanOrEqual(rowOf(floorLayout, "design"));
      expect(rowOf(floorLayout, "dev")).toBeLessThanOrEqual(rowOf(floorLayout, "ops"));
    });

    it("ends the last belt of each feeder at the merger", () => {
      // Each feeder's last belt ends at the merger column of the line it feeds.
      for (const feeder of ["design", "ops"]) {
        const outBeltLayout: BeltLayout = floorLayout.belts.filter((belt) => belt.lineKey === feeder && belt.stepLabel === null).at(-1)!;
        expect(outBeltLayout.rect.x + outBeltLayout.rect.w).toBe(developmentMergerLayout.rect.x);
      }
    });

    it("joins the rows of the feeders to the merger by collecting belts", () => {
      // Collector belts join the rows of the feeders to the merger.
      const collectingBeltLayouts: BeltLayout[] = floorLayout.belts.filter((belt) => belt.lineKey === "dev" && belt.flow !== Flow.East);
      expect(collectingBeltLayouts.map((belt) => belt.flow).sort()).toEqual([Flow.North, Flow.South]);
    });

    it("turns the outermost feeders onto the collecting belts through corners", () => {
      // The outermost feeders turn onto them through corners; the merger takes them in from both sides.
      const cornerBeltJunctionLayouts: BeltJunctionLayout[] = floorLayout.junctions.filter((junction) => junction.lineKey === "dev" && junction.kind === BeltJunctionKind.Corner);
      expect(cornerBeltJunctionLayouts.map((corner) => corner.turn).sort()).toEqual([Flow.North, Flow.South]);
      for (const cornerJunctionLayout of cornerBeltJunctionLayouts) {
        expect(cornerJunctionLayout.rect.x).toBe(developmentMergerLayout.rect.x);
      }
      expect(developmentMergerLayout.inlets).toEqual([Side.North, Side.South]);
    });

    it("lays a chest per exit", () => {
      expect(floorLayout.chests).toHaveLength(3);
    });

    it("keeps its parts apart inside the floor", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
      expectWorkItemsInPlace(floorLayout);
    });
  });

  it("puts every line of a factory with two separate flows on the floor", () => {
    const twoFlowsFloorConfiguration: FloorConfiguration = floorConfigurationOf([line("a", 1, feeds("b")), line("b", 1, endsLineDestination), line("c", 2, endsLineDestination)]);
    const floorLayout: FloorLayout = layoutFloor(twoFlowsFloorConfiguration, snapshot(twoFlowsFloorConfiguration, () => 1));
    expect(new Set(floorLayout.stations.map((station) => station.lineKey))).toEqual(new Set(["a", "b", "c"]));
    expect(rowOf(floorLayout, "c")).toBeGreaterThan(rowOf(floorLayout, "b"));
    expectNothingOverlaps(floorLayout);
    expectEverythingInside(floorLayout);
  });

  describe("the sample floor of the example configuration", () => {
    const floorLayout: FloorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, sampleFloor as FloorSnapshot);

    it("lays every station of the configuration", () => {
      expect(floorLayout.stations).toHaveLength(10);
    });

    it("lays every work item of the snapshot", () => {
      const floorWorkItems: FloorWorkItem[] = (sampleFloor as FloorSnapshot).line_floors.flatMap((each) => each.station_floors.flatMap((s) => s.floor_work_items));
      expect(floorLayout.workItems).toHaveLength(floorWorkItems.length);
    });

    it("joins the three feeders of development by one merger", () => {
      expect(floorLayout.mergers).toHaveLength(1);
      // Technical requirements meet development head on; the two other feeders come in through corners.
      expect(floorLayout.mergers[0]!.inlets).toEqual([Side.North, Side.West, Side.South]);
      expect(floorLayout.junctions.map((junction) => junction.kind)).toEqual([BeltJunctionKind.Corner, BeltJunctionKind.Corner]);
    });

    it("lays a row per line", () => {
      expect(floorLayout.rows.map((row) => row.lineKey)).toEqual(["functional", "technical", "bugs", "development"]);
    });

    it("lays the storage of development", () => {
      expect(floorLayout.storages.map((storage) => [storage.lineKey, storage.storage.work_item_count > 0])).toEqual([["development", true]]);
    });

    it("keeps its parts apart inside the floor", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
      expectWorkItemsInPlace(floorLayout);
    });
  });

  describe("the storage of a line with feeders", () => {
    const fedFloorConfiguration: FloorConfiguration = floorConfigurationOf([line("spec", 1, feeds("dev")), line("ops", 1, feeds("dev")), withStorage(line("dev", 2, endsLineDestination))]);
    const floorLayout: FloorLayout = layoutFloor(fedFloorConfiguration, snapshot(fedFloorConfiguration, () => 3));
    const storageLayout: StorageLayout = floorLayout.storages[0]!;

    it("is laid once, with its count", () => {
      expect(floorLayout.storages).toHaveLength(1);
      expect(storageLayout.lineKey).toBe("dev");
      expect(storageLayout.storage.work_item_count).toBe(5);
    });

    it("stands right after the merger, on the row of the line", () => {
      const mergerLayout: MergerLayout = floorLayout.mergers.find((each) => each.intoLineKey === "dev")!;
      expect(storageLayout.rect.x).toBe(mergerLayout.rect.x + mergerLayout.rect.w);
      expect(storageLayout.rect.y + storageLayout.rect.h / 2).toBe(rowOf(floorLayout, "dev"));
    });

    it("stands right before the first belt of the line", () => {
      const intakeBeltLayout: BeltLayout = floorLayout.belts.find((belt) => belt.stepLabel === "dev::0")!;
      expect(intakeBeltLayout.rect.x).toBe(storageLayout.rect.x + storageLayout.rect.w);
    });

    it("keeps the parts of the floor apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
      expectWorkItemsInPlace(floorLayout);
    });
  });

  it("gives each line that ends its own silo", () => {
    const twoLinesFloorConfiguration: FloorConfiguration = floorConfigurationOf([line("a", 1, endsLineDestination), line("b", 1, endsLineDestination)]);
    const floorSnapshot: FloorSnapshot = snapshot(twoLinesFloorConfiguration, () => 1);
    floorSnapshot.line_floors[0]!.released_work_item_count = 2;
    floorSnapshot.line_floors[1]!.released_work_item_count = 5;
    floorSnapshot.line_floors[1]!.silo = { loading_rocket: null, loading_rocket_work_items: [], launched_rockets: [], closed_work_item_count: 5 };
    const floorLayout: FloorLayout = layoutFloor(twoLinesFloorConfiguration, floorSnapshot);
    expect(floorLayout.silos.map((each) => [each.lineKey, each.released, each.silo.loading_rocket?.work_item_count ?? null])).toEqual([
      ["a", 2, 2],
      ["b", 5, null],
    ]);
  });

  describe("the silo of a line that feeds another", () => {
    const chainFloorConfiguration: FloorConfiguration = floorConfigurationOf([withExits(line("spec", 2, feeds("dev")), 1), line("dev", 1, endsLineDestination)]);
    const floorSnapshot: FloorSnapshot = snapshot(chainFloorConfiguration, () => 3);
    floorSnapshot.line_floors[0]!.silo = { ...silo, closed_work_item_count: 4 };
    const floorLayout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    const smallSiloLayout: SiloLayout = floorLayout.silos[0]!;

    it("is small, unlike the silo of a line that ends", () => {
      expect(floorLayout.silos.map((each) => [each.lineKey, each.small])).toEqual([
        ["spec", true],
        ["dev", false],
      ]);
      expect(smallSiloLayout.rect.w).toBeLessThan(floorLayout.silos[1]!.rect.w);
    });

    it("holds what its line released", () => {
      expect(smallSiloLayout.released).toBe(4);
      expect(smallSiloLayout.silo.loading_rocket?.work_item_count).toBe(2);
    });

    it("stands after the exit chests", () => {
      const chestLayout: ChestLayout = floorLayout.chests.find((chest) => chest.lineKey === "spec")!;
      expect(smallSiloLayout.rect.x).toBeGreaterThan(chestLayout.rect.x + chestLayout.rect.w);
    });

    it("stands beside the last station, below the belts of the row", () => {
      const lastStationLayout: StationLayout = stationsOf(floorLayout, "spec")[1]!;
      const rowLayout: RowLayout = floorLayout.rows.find((each) => each.lineKey === "spec")!;
      expect(smallSiloLayout.rect.x).toBeGreaterThan(lastStationLayout.rect.x + lastStationLayout.rect.w);
      expect(smallSiloLayout.rect.x + smallSiloLayout.rect.w).toBeLessThanOrEqual(rowLayout.endX);
      expect(smallSiloLayout.rect.y).toBeGreaterThan(rowLayout.y);
    });

    it("keeps the parts of the floor apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  function stray(id: number): StrayWorkItem {
    return {
      work_item_id: id,
      iid: id,
      project_path: "group/project",
      title: `Stray ${id}`,
      web_url: "https://gitlab.example/stray",
      assignees: [],
      feature_ids: [],
      client_key: null,
      labels: [],
      updated_at: "2026-11-03T09:00:00Z",
    };
  }

  describe("the work items spilled by a line", () => {
    const chainFloorConfiguration: FloorConfiguration = floorConfigurationOf([withExits(line("spec", 1, feeds("dev")), 1), withStorage(line("dev", 2, endsLineDestination))]);
    const floorSnapshot: FloorSnapshot = snapshot(chainFloorConfiguration, () => 3);
    floorSnapshot.line_floors[1]!.spilled_work_items = [stray(1), stray(2)];
    const floorLayout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    const spillLayout: SpillLayout = floorLayout.spills[0]!;
    const firstBeltLayout: BeltLayout = floorLayout.belts.find((belt) => belt.stepLabel === "dev::0")!;

    it("lie nowhere for a line that spilled none", () => {
      expect(floorLayout.spills.map((each) => [each.lineKey, each.workItems.length])).toEqual([["dev", 2]]);
    });

    it("lie below the first belt of the line", () => {
      expect(spillLayout.rect.x).toBe(firstBeltLayout.rect.x);
      expect(spillLayout.rect.x + spillLayout.rect.w).toBeLessThanOrEqual(firstBeltLayout.rect.x + firstBeltLayout.rect.w);
      expect(spillLayout.rect.y).toBeGreaterThan(firstBeltLayout.rect.y + firstBeltLayout.rect.h);
    });

    it("stay clear of the other parts", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the parked tank of a line", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([withParked(line("spec", 1, feeds("dev"))), withParked(withStorage(line("dev", 2, endsLineDestination)))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.line_floors[1]!.parked_tank_floors[0]!.stray_work_items = [stray(1), stray(2), stray(3)];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    it("is not laid for a line that parked nothing", () => {
      expect(floorLayout.parkedTanks.map((each) => [each.lineKey, each.name, each.workItems.length])).toEqual([["dev", "Stale", 3]]);
    });

    it("stands under the storage of the line", () => {
      const tankRect: Rect = floorLayout.parkedTanks[0]!.rect;
      const storageRect: Rect = floorLayout.storages[0]!.rect;
      expect(tankRect.x).toBeGreaterThanOrEqual(storageRect.x);
      expect(tankRect.x + tankRect.w).toBeLessThanOrEqual(storageRect.x + storageRect.w);
      expect(tankRect.y).toBeGreaterThanOrEqual(storageRect.y + storageRect.h);
    });

    it("stays clear of the other parts", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("two parked tanks of a line", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([withParked(withStorage(line("dev", 2, endsLineDestination)), 2)]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.line_floors[0]!.parked_tank_floors[0]!.stray_work_items = [stray(1)];
    floorSnapshot.line_floors[0]!.parked_tank_floors[1]!.stray_work_items = [stray(2), stray(3)];
    floorSnapshot.line_floors[0]!.spilled_work_items = [stray(4)];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const [firstRect, secondRect]: Rect[] = floorLayout.parkedTanks.map((each) => each.rect);
    const storageRect: Rect = floorLayout.storages[0]!.rect;

    it("keep their name, label, tone", () => {
      expect(floorLayout.parkedTanks.map((each) => [each.name, each.label, each.tone, each.workItems.length])).toEqual([
        ["Stale", "dev::stale", 0, 1],
        ["Waiting", "dev::waiting", 1, 2],
      ]);
    });

    it("stand side by side", () => {
      expect(firstRect!.y).toBe(secondRect!.y);
      expect(secondRect!.x).toBeGreaterThanOrEqual(firstRect!.x + firstRect!.w);
    });

    it("stand under the storage of the line", () => {
      expect(firstRect!.x).toBeGreaterThanOrEqual(storageRect.x);
      expect(secondRect!.x + secondRect!.w).toBeLessThanOrEqual(storageRect.x + storageRect.w);
      expect(firstRect!.y).toBeGreaterThanOrEqual(storageRect.y + storageRect.h);
    });

    it("stay clear of the spilled work items", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the ore patches", () => {
    const chainFloorConfiguration: FloorConfiguration = floorConfigurationOf([line("spec", 1, feeds("dev")), line("dev", 2, endsLineDestination)]);
    const floorSnapshot: FloorSnapshot = snapshot(chainFloorConfiguration, () => 3);
    const floorLayoutWithout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    floorSnapshot.ore_patches = [
      { name: "support", work_item_count: 193, stray_work_items: [] },
      { name: "No category", work_item_count: 120, stray_work_items: [] },
      { name: "prospection", work_item_count: 14, stray_work_items: [] },
      { name: "dag", work_item_count: 1, stray_work_items: [] },
      { name: "huge", work_item_count: 5000, stray_work_items: [] },
    ];
    const floorLayout: FloorLayout = layoutFloor(chainFloorConfiguration, floorSnapshot);
    const sides: number[] = floorLayout.ores.map((each) => each.rect.w);

    it("come in the order of the snapshot", () => {
      expect(floorLayout.ores.map((each) => each.patch.name)).toEqual(["support", "No category", "prospection", "dag", "huge"]);
    });

    it("are larger for a larger count", () => {
      expect(sides[0]!).toBeGreaterThan(sides[1]!);
      expect(sides[1]!).toBeGreaterThan(sides[2]!);
      expect(sides[2]!).toBeGreaterThan(sides[3]!);
    });

    it("stop growing at the width of the strip", () => {
      // The side stops growing, so a huge patch stays inside the strip.
      expect(sides[4]!).toBe(5);
    });

    it("are squares left of every line", () => {
      for (const ore of floorLayout.ores) {
        expect(ore.rect.w).toBe(ore.rect.h);
        for (const row of floorLayout.rows) {
          expect(ore.rect.x + ore.rect.w, `ore ${ore.patch.name} left of line ${row.lineKey}`).toBeLessThan(row.startX);
        }
      }
    });

    it("move the lines right without squeezing them", () => {
      // The lines are moved right by the strip, not squeezed.
      expect(floorLayout.width).toBeGreaterThan(floorLayoutWithout.width);
      expect(floorLayout.rows[0]!.endX - floorLayout.rows[0]!.startX).toBe(floorLayoutWithout.rows[0]!.endX - floorLayoutWithout.rows[0]!.startX);
      expect(floorLayoutWithout.ores).toEqual([]);
    });

    it("keep the parts of the floor apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
      expectWorkItemsInPlace(floorLayout);
    });
  });

  it("joins a middle feeder that is not level with the merger through a side inlet", () => {
    const fourFeedersFloorConfiguration: FloorConfiguration = floorConfigurationOf([
      line("a", 1, feeds("dev")),
      line("b", 1, feeds("dev")),
      line("c", 1, feeds("dev")),
      line("d", 1, feeds("dev")),
      line("dev", 1, endsLineDestination),
    ]);
    const floorLayout: FloorLayout = layoutFloor(fourFeedersFloorConfiguration, snapshot(fourFeedersFloorConfiguration, () => 1));
    expect(floorLayout.junctions.map((junction) => junction.kind).sort()).toEqual([BeltJunctionKind.Corner, BeltJunctionKind.Corner, BeltJunctionKind.Tee, BeltJunctionKind.Tee]);
    const teeBeltJunctionLayouts: BeltJunctionLayout[] = floorLayout.junctions.filter((junction) => junction.kind === BeltJunctionKind.Tee);
    for (const teeJunctionLayout of teeBeltJunctionLayouts) {
      const collectingBeltLayout: BeltLayout | undefined = floorLayout.belts.find((belt) => belt.flow !== Flow.East && contains(belt.rect, { x: teeJunctionLayout.rect.x + 0.5, y: teeJunctionLayout.rect.y + 0.5 }));
      expect(collectingBeltLayout?.flow).toBe(teeJunctionLayout.turn);
    }
    expectNothingOverlaps(floorLayout);
  });

  it("lays out a floor crowded with 300 work items quickly, every shown work item in place", () => {
    const crowdedFloorSnapshot: FloorSnapshot = stressSnapshot(sampleFloorConfiguration as FloorConfiguration, 300);
    const startMs: number = performance.now();
    const floorLayout: FloorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, crowdedFloorSnapshot);
    expect(performance.now() - startMs).toBeLessThan(50);
    const overflowCount: number = floorLayout.belts.reduce((sum, belt) => sum + (belt.overflow?.count ?? 0), 0);
    const floorWorkItemsInWork: FloorWorkItem[] = crowdedFloorSnapshot.line_floors.flatMap((each) => each.station_floors).flatMap((station) => station.floor_work_items);
    expect(floorLayout.workItems.length + overflowCount).toBe(floorWorkItemsInWork.length);
    expectNothingOverlaps(floorLayout);
    expectEverythingInside(floorLayout);
    expectWorkItemsInPlace(floorLayout);
  });

  it("shows a count instead of the work items that do not fit on a belt", () => {
    const singleLineFloorConfiguration: FloorConfiguration = floorConfigurationOf([line("dev", 1, endsLineDestination)]);
    const floorLayout: FloorLayout = layoutFloor(singleLineFloorConfiguration, snapshot(singleLineFloorConfiguration, () => 60));
    const beltLayout: BeltLayout = floorLayout.belts.find((candidate) => candidate.stepLabel === "dev::0")!;
    const workItemCountOnBelt: number = floorLayout.workItems.filter((placed) => placed.on === LinePart.Belt).length;
    expect(beltLayout.overflow).not.toBeNull();
    expect(workItemCountOnBelt + beltLayout.overflow!.count).toBe(58);
    expect(contains(beltLayout.rect, beltLayout.overflow!.at)).toBe(true);
    expectWorkItemsInPlace(floorLayout);
  });

  it("piles the oldest waiting work item nearest the station entrance", () => {
    const singleLineFloorConfiguration: FloorConfiguration = floorConfigurationOf([line("dev", 1, endsLineDestination)]);
    const floorSnapshot: FloorSnapshot = snapshot(singleLineFloorConfiguration, () => 6);
    const floorLayout: FloorLayout = layoutFloor(singleLineFloorConfiguration, floorSnapshot);
    const waitingFloorWorkItems: FloorWorkItem[] = floorSnapshot.line_floors[0]!.station_floors[0]!.floor_work_items.filter((each) => each.work_item_place === WorkItemPlace.Waiting);
    const xOf = (id: number): number => floorLayout.workItems.find((placed) => placed.workItem.work_item_id === id)!.centre.x;
    expect(xOf(waitingFloorWorkItems[0]!.work_item_id)).toBeGreaterThan(xOf(waitingFloorWorkItems[3]!.work_item_id));
  });

  const centreX = (rect: Rect): number => rect.x + rect.w / 2;
  const bottom = (rect: Rect): number => rect.y + rect.h;
  const right = (rect: Rect): number => rect.x + rect.w;
  const factoryLayoutOf = (floorLayout: FloorLayout, factoryKey: string): FactoryLayout => floorLayout.factories.find((each) => each.factoryKey === factoryKey)!;
  const inside = (outer: Rect, inner: Rect): boolean => contains(outer, { x: inner.x, y: inner.y }) && contains(outer, { x: right(inner), y: bottom(inner) });
  /** Everything laid out for one line: its stations, belts, storage, platform or silo, parked tanks and spilled items. */
  const partsOf = (floorLayout: FloorLayout, lineKey: string): Rect[] =>
    [floorLayout.stations, floorLayout.belts, floorLayout.storages, floorLayout.silos, floorLayout.parkedTanks, floorLayout.spills]
      .flat()
      .filter((part) => part.lineKey === lineKey)
      .map((part) => part.rect);

  /** spec feeds dev (rockets); two columns flowing down in the group "From us"; one flowing up in the group "By e-mail"; two ore patches. */
  function threeFactories(): FloorLayout {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      line("spec", 1, feeds("dev")),
      withParked(withStorage(line("dev", 3, endsLineDestination))),
      byTrain(withParked(withStorage(line("us", 2, endsLineDestination))), "From us"),
      byTrain(line("them", 1, endsLineDestination), "From us"),
      byTrainUp(withStorage(line("mail", 1, endsLineDestination)), "By e-mail"),
    ]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.ore_patches = [
      { name: "mobile", work_item_count: 40, stray_work_items: [] },
      { name: "web", work_item_count: 10, stray_work_items: [] },
    ];
    for (const key of ["dev", "us", "mail"]) {
      const lineFloor: LineFloor = floorSnapshot.line_floors.find((each) => each.key === key)!;
      lineFloor.spilled_work_items = [stray(900)];
      lineFloor.parked_tank_floors = lineFloor.parked_tank_floors.map((tank) => ({ ...tank, workItems: [stray(901)] }));
    }
    return layoutFloor(floorConfiguration, floorSnapshot);
  }

  describe("three factories", () => {
    const floorLayout: FloorLayout = threeFactories();

    it("come in the order of their zones, each under its configured name", () => {
      expect(floorLayout.factories.map((each) => [each.factoryKey, each.name, each.lineKeys])).toEqual([
        ["Main", "Main", ["spec", "dev"]],
        ["From clients", "From clients", ["mail"]],
        ["From us", "From us", ["us", "them"]],
      ]);
    });

    it("hold every part of their lines", () => {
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

    it("hold the ore in the factory the configuration names", () => {
      expect(floorLayout.ores).toHaveLength(2);
      for (const ore of floorLayout.ores) {
        expect(inside(factoryLayoutOf(floorLayout, "Main").rect, ore.rect)).toBe(true);
      }
    });

    it("keep their parts apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  it("stands the factories at least the base width of a corridor apart", () => {
    const rects: Rect[] = threeFactories().factories.map((each) => each.rect);
    for (let firstIndex: number = 0; firstIndex < rects.length; firstIndex += 1) {
      for (let secondIndex: number = firstIndex + 1; secondIndex < rects.length; secondIndex += 1) {
        const acrossDistance: number = Math.max(rects[secondIndex]!.x - right(rects[firstIndex]!), rects[firstIndex]!.x - right(rects[secondIndex]!));
        const downDistance: number = Math.max(rects[secondIndex]!.y - bottom(rects[firstIndex]!), rects[firstIndex]!.y - bottom(rects[secondIndex]!));
        expect(Math.max(acrossDistance, downDistance)).toBeGreaterThanOrEqual(CORRIDOR_BASE_WIDTH);
      }
    }
  });

  describe("the places of three factories", () => {
    const floorLayout: FloorLayout = threeFactories();
    const [mainRect, clientsFactoryRect, usFactoryRect]: Rect[] = ["Main", "From clients", "From us"].map((factoryKey) => factoryLayoutOf(floorLayout, factoryKey).rect);

    it("put the factories of zone column B right of the one in A", () => {
      expect(right(mainRect!)).toBeLessThan(clientsFactoryRect!.x);
      expect(right(mainRect!)).toBeLessThan(usFactoryRect!.x);
    });

    it("put the factory of zone row 1 above the one in row 2", () => {
      expect(clientsFactoryRect!.x).toBe(usFactoryRect!.x);
      expect(bottom(clientsFactoryRect!)).toBeLessThan(usFactoryRect!.y);
    });

    it("are inside the floor", () => {
      for (const factoryRect of [mainRect!, clientsFactoryRect!, usFactoryRect!]) {
        expect(inside({ x: 0, y: 0, w: floorLayout.width, h: floorLayout.height }, factoryRect)).toBe(true);
      }
    });
  });

  const onTrack = (trackLayout: TrackLayout, stopPoint: Point): boolean =>
    sidesOf(trackLayout).some(
      ({ fromPoint, toPoint }) =>
        stopPoint.x >= Math.min(fromPoint.x, toPoint.x) && stopPoint.x <= Math.max(fromPoint.x, toPoint.x) && stopPoint.y >= Math.min(fromPoint.y, toPoint.y) && stopPoint.y <= Math.max(fromPoint.y, toPoint.y),
    );

  it("stops the trains of a track once inside each of its two factories", () => {
    const floorLayout: FloorLayout = threeFactories();
    for (const track of floorLayout.tracks) {
      expect(track.stops.map((stop) => stop.factoryKey)).toEqual(track.linkedFactoryKeys);
      for (const stop of track.stops) {
        expect(contains(factoryLayoutOf(floorLayout, stop.factoryKey).rect, stop.at)).toBe(true);
        expect(onTrack(track, stop.at)).toBe(true);
      }
    }
  });

  describe("the tracks between the factories", () => {
    const floorLayout: FloorLayout = threeFactories();
    const solids: NamedRect[] = solidRects(floorLayout);

    it("run clear of everything laid for the lines", () => {
      for (const track of floorLayout.tracks) {
        for (const side of sidesOf(track)) {
          expect(solids.filter((solid) => overlaps(solid.rect, groundOf(side))).map((solid) => solid.name)).toEqual([]);
        }
      }
    });

    it("have platforms inside a factory, clear of its lines, clear of the tracks", () => {
      expect(floorLayout.yardPlatforms.length).toBeGreaterThan(0);
      for (const yardPlatformLayout of floorLayout.yardPlatforms) {
        expect(inside(factoryLayoutOf(floorLayout, yardPlatformLayout.factoryKey).rect, yardPlatformLayout.rect)).toBe(true);
        expect(solids.filter((solid) => overlaps(solid.rect, yardPlatformLayout.rect)).map((solid) => solid.name)).toEqual([]);
        for (const track of floorLayout.tracks) {
          expect(sidesOf(track).some((side) => overlaps(groundOf(side), yardPlatformLayout.rect))).toBe(false);
        }
      }
    });
  });

  describe("two factories, when one of them has columns", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([line("dev", 2, endsLineDestination), byTrain(line("us", 1, endsLineDestination), "From us")]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));

    it("come in the order of their zones, the one in zone column B on the right", () => {
      expect(floorLayout.factories.map((each) => each.factoryKey)).toEqual(["Main", "From us"]);
      expect(right(factoryLayoutOf(floorLayout, "Main").rect)).toBeLessThan(factoryLayoutOf(floorLayout, "From us").rect.x);
    });

    it("are linked by one track", () => {
      expect(floorLayout.tracks.map((track) => track.linkedFactoryKeys)).toEqual([["Main", "From us"]]);
    });

    it("keep their parts apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("one factory, when no line ships by train", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([line("spec", 1, feeds("dev")), line("dev", 2, endsLineDestination)]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));

    it("holds every line", () => {
      expect(floorLayout.factories.map((each) => [each.factoryKey, each.name, each.lineKeys])).toEqual([["Main", "Main", ["spec", "dev"]]]);
    });

    it("is laid without any track", () => {
      expect(floorLayout.tracks).toEqual([]);
      expect(floorLayout.yardPlatforms).toEqual([]);
    });

    it("holds everything laid for the lines", () => {
      for (const solid of solidRects(floorLayout)) {
        expect(inside(floorLayout.factories[0]!.rect, solid.rect), solid.name).toBe(true);
      }
    });
  });

  describe("a line that ships by train", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withStorage(line("support", 2, endsLineDestination)))]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const storageRect: Rect = floorLayout.storages[0]!.rect;
    const [firstRect, secondRect]: Rect[] = stationsOf(floorLayout, "support").map((station) => station.rect);
    const platformSiloLayout: SiloLayout = floorLayout.silos[0]!;
    const beltLayouts: BeltLayout[] = floorLayout.belts.filter((belt) => belt.lineKey === "support");
    const axisX: number = centreX(storageRect);

    it("ends at the platform of a train", () => {
      expect(platformSiloLayout.vehicle).toBe(Shipping.Train);
      expect(platformSiloLayout.silo).toEqual(silo);
    });

    it("has belts flowing south only", () => {
      expect(beltLayouts.map((belt) => [belt.flow, belt.stepLabel])).toEqual([
        [Flow.South, "support::0"],
        [Flow.South, "support::1"],
        [Flow.South, null],
      ]);
    });

    it("stands on one vertical axis", () => {
      // Everything is on one vertical axis.
      for (const rect of [firstRect!, secondRect!, platformSiloLayout.rect, ...beltLayouts.map((belt) => belt.rect)]) {
        expect(centreX(rect)).toBe(axisX);
      }
      expect(floorLayout.columns).toEqual([{ lineKey: "support", x: axisX, top: storageRect.y, bottom: bottom(platformSiloLayout.rect), left: axisX - 1.5, right: axisX + 3, byEmail: false, flow: FactoryFlow.Down }]);
    });

    it("runs across no row", () => {
      // The line runs across no row.
      expect(floorLayout.rows).toEqual([]);
    });

    it("runs top to bottom, each belt reaching what is under it", () => {
      // Top to bottom, each belt reaching the station or the platform under it.
      expect(beltLayouts[0]!.rect.y).toBe(bottom(storageRect));
      expect(firstRect!.y).toBe(bottom(beltLayouts[0]!.rect));
      expect(beltLayouts[1]!.rect.y).toBe(bottom(firstRect!));
      expect(secondRect!.y).toBe(bottom(beltLayouts[1]!.rect));
      expect(beltLayouts[2]!.rect.y).toBe(bottom(secondRect!));
      expect(platformSiloLayout.rect.y).toBe(bottom(beltLayouts[2]!.rect));
    });

    it("keeps its parts apart inside the floor", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the waiting work items of a column", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(line("support", 1, endsLineDestination))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration, () => 5);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const stationRect: Rect = stationsOf(floorLayout, "support")[0]!.rect;
    const beltRect: Rect = floorLayout.belts.find((each) => each.stepLabel === "support::0")!.rect;
    const waitingFloorWorkItems: FloorWorkItem[] = floorSnapshot.line_floors[0]!.station_floors[0]!.floor_work_items.filter((each) => each.work_item_place === WorkItemPlace.Waiting);
    const workItemLayoutOf = (id: number): WorkItemLayout => floorLayout.workItems.find((placed) => placed.workItem.work_item_id === id)!;
    const depths: number[] = waitingFloorWorkItems.map((each) => workItemLayoutOf(each.work_item_id).centre.y);

    it("are laid with the work items in work, each in its place", () => {
      expect(floorLayout.workItems).toHaveLength(5);
      expectWorkItemsInPlace(floorLayout);
    });

    it("are piled on the belt above their station", () => {
      for (const waitingFloorWorkItem of waitingFloorWorkItems) {
        expect(workItemLayoutOf(waitingFloorWorkItem.work_item_id).on).toBe(LinePart.Belt);
        expect(workItemLayoutOf(waitingFloorWorkItem.work_item_id).centre.y).toBeLessThan(stationRect.y);
        expect(workItemLayoutOf(waitingFloorWorkItem.work_item_id).centre.y).toBeGreaterThan(beltRect.y);
      }
    });

    it("are piled with the oldest nearest the station", () => {
      // The oldest waiting item is the lowest: nearest the station's entrance.
      expect(Math.max(...depths)).toBe(depths[0]);
      expect(depths[2]!).toBeLessThan(depths[0]!);
    });
  });

  it("lays the work items spilled by a column beside its first belt", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withStorage(line("support", 2, endsLineDestination)))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.line_floors[0]!.spilled_work_items = [stray(1), stray(2)];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    const spillLayout: SpillLayout = floorLayout.spills[0]!;
    const firstBeltRect: Rect = floorLayout.belts.find((belt) => belt.stepLabel === "support::0")!.rect;
    expect([spillLayout.lineKey, spillLayout.workItems.length]).toEqual(["support", 2]);
    expect(spillLayout.rect.x).toBeGreaterThanOrEqual(firstBeltRect.x + firstBeltRect.w);
    expect(spillLayout.rect.y).toBeGreaterThanOrEqual(firstBeltRect.y);
    expectNothingOverlaps(floorLayout);
    expectEverythingInside(floorLayout);
  });

  describe("the parked tank of a column", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      byTrain(withParked(withStorage(line("support", 2, endsLineDestination)))),
      byTrain(withParked(withStorage(line("other", 2, endsLineDestination)))),
    ]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.line_floors[0]!.parked_tank_floors[0]!.stray_work_items = [stray(1), stray(2)];
    floorSnapshot.line_floors[0]!.spilled_work_items = [stray(3)];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const tankRect: Rect = floorLayout.parkedTanks[0]!.rect;
    const [storageRect, nextStorageRect]: Rect[] = floorLayout.storages.map((each) => each.rect);

    it("is not laid for a column that parked nothing", () => {
      expect(floorLayout.parkedTanks.map((each) => [each.lineKey, each.workItems.length])).toEqual([["support", 2]]);
    });

    it("stands beside its storage, level with it", () => {
      expect(tankRect.x).toBeGreaterThanOrEqual(storageRect!.x + storageRect!.w);
      expect(tankRect.y).toBeGreaterThanOrEqual(storageRect!.y);
      expect(bottom(tankRect)).toBeLessThanOrEqual(bottom(storageRect!));
    });

    it("pushes the next column further right", () => {
      expect(nextStorageRect!.x).toBeGreaterThanOrEqual(tankRect.x + tankRect.w);
    });

    it("stays clear of the other parts", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe.each([
    [FactoryFlow.Down, byTrain],
    [FactoryFlow.Up, byTrainUp],
  ])("two parked tanks of a column that flows %s", (_flow, column) => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([column(withParked(withStorage(line("support", 2, endsLineDestination)), 2)), column(withStorage(line("other", 2, endsLineDestination)))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.line_floors[0]!.parked_tank_floors[0]!.stray_work_items = [stray(1)];
    floorSnapshot.line_floors[0]!.parked_tank_floors[1]!.stray_work_items = [stray(2)];
    floorSnapshot.line_floors[0]!.spilled_work_items = [stray(3)];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const [firstRect, secondRect]: Rect[] = floorLayout.parkedTanks.map((each) => each.rect);
    const [storageRect, nextStorageRect]: Rect[] = floorLayout.storages.map((each) => each.rect);

    it("keep their label with their tone", () => {
      expect(floorLayout.parkedTanks.map((each) => [each.label, each.tone])).toEqual([
        ["support::stale", 0],
        ["support::waiting", 1],
      ]);
    });

    it("stand one above the other", () => {
      expect(secondRect!.x).toBe(firstRect!.x);
      expect(secondRect!.y).toBeGreaterThanOrEqual(bottom(firstRect!));
    });

    it("stand beside the storage, no taller than it", () => {
      expect(firstRect!.x).toBeGreaterThanOrEqual(storageRect!.x + storageRect!.w);
      expect(firstRect!.y).toBeGreaterThanOrEqual(storageRect!.y);
      expect(bottom(secondRect!)).toBeLessThanOrEqual(bottom(storageRect!));
    });

    it("push the next column further right", () => {
      expect(nextStorageRect!.x).toBeGreaterThanOrEqual(firstRect!.x + firstRect!.w);
    });

    it("stay clear of the other parts", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  it("draws no tank for a parked tank holding nothing, the other standing where a lone tank does", () => {
    const loneTankFloorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withParked(withStorage(line("support", 2, endsLineDestination))))]);
    const loneFloorSnapshot: FloorSnapshot = snapshot(loneTankFloorConfiguration);
    loneFloorSnapshot.line_floors[0]!.parked_tank_floors[0]!.stray_work_items = [stray(1)];
    const twoTanksFloorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(withParked(withStorage(line("support", 2, endsLineDestination)), 2))]);
    const twoFloorSnapshot: FloorSnapshot = snapshot(twoTanksFloorConfiguration);
    twoFloorSnapshot.line_floors[0]!.parked_tank_floors[1]!.stray_work_items = [stray(1)];

    const parkedTankLayouts: ParkedTankLayout[] = layoutFloor(twoTanksFloorConfiguration, twoFloorSnapshot).parkedTanks;
    expect(parkedTankLayouts.map((each) => [each.label, each.tone])).toEqual([["support::waiting", 1]]);
    expect(parkedTankLayouts[0]!.rect).toEqual(layoutFloor(loneTankFloorConfiguration, loneFloorSnapshot).parkedTanks[0]!.rect);
  });

  it("stands the parked tank of a column that flows up beside its storage too", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(withParked(withStorage(line("mail", 2, endsLineDestination))))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.line_floors[0]!.parked_tank_floors[0]!.stray_work_items = [stray(1)];
    floorSnapshot.line_floors[0]!.spilled_work_items = [stray(2)];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    const tankRect: Rect = floorLayout.parkedTanks[0]!.rect;
    const storageRect: Rect = floorLayout.storages[0]!.rect;
    expect(tankRect.x).toBeGreaterThanOrEqual(storageRect.x + storageRect.w);
    expect(tankRect.y).toBeGreaterThanOrEqual(storageRect.y);
    expect(bottom(tankRect)).toBeLessThanOrEqual(bottom(storageRect));
    expectNothingOverlaps(floorLayout);
    expectEverythingInside(floorLayout);
  });

  interface ChestWithNameRoom {
    chestLayout: ChestLayout;
    /** The ground under the chest where the name of the exit is written. */
    nameRoomRect: Rect;
  }

  describe.each([FactoryFlow.Down, FactoryFlow.Up] as const)("the exit chests of a column that flows %s", (columnFlow) => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.ColumnsWithExits];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const columnKeys: string[] = floorLayout.columns.filter((column) => column.flow === columnFlow).map((column) => column.lineKey);
    const chestLayouts: ChestLayout[] = floorLayout.chests.filter((chest) => columnKeys.includes(chest.lineKey));
    /** The ground under an exit chest where its name is written. */
    const nameRoomOf = ({ rect }: ChestLayout): Rect => ({ x: rect.x, y: bottom(rect), w: EXIT_NAME_WIDTH, h: EXIT_NAME_ROOM_HEIGHT });
    const chestsWithNameRoom: ChestWithNameRoom[] = chestLayouts.map((chestLayout) => ({ chestLayout, nameRoomRect: nameRoomOf(chestLayout) }));
    const lastStationRectOf = (lineKey: string): Rect => stationsOf(floorLayout, lineKey).at(-1)!.rect;
    const platformRectOf = (lineKey: string): Rect => floorLayout.silos.find((each) => each.lineKey === lineKey)!.rect;

    it("are one per exit, with its count", () => {
      expect(chestLayouts.map(({ lineKey, exitLabel, count }) => [lineKey, exitLabel, count])).toEqual([
        [`claims-${columnFlow}`, `claims-${columnFlow}::exit-0`, 3],
        [`claims-${columnFlow}`, `claims-${columnFlow}::exit-1`, 4],
        [`claims-${columnFlow}`, `claims-${columnFlow}::exit-2`, 5],
        [`returns-${columnFlow}`, `returns-${columnFlow}::exit-0`, 3],
        [`returns-${columnFlow}`, `returns-${columnFlow}::exit-1`, 4],
        [`repairs-${columnFlow}`, `repairs-${columnFlow}::exit-0`, 3],
      ]);
    });

    it("stand beside the last belt of their column", () => {
      for (const { lineKey, rect } of chestLayouts) {
        const lastBeltRect: Rect = floorLayout.belts.find((belt) => belt.lineKey === lineKey && belt.stepLabel === null)!.rect;
        expect(rect.x).toBeGreaterThan(right(lastBeltRect));
        expect(rect.y).toBeGreaterThan(lastBeltRect.y);
        expect(bottom(rect)).toBeLessThan(bottom(lastBeltRect));
      }
    });

    it("keep the parts of the floor apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("have names that touch no part of the floor", () => {
      const solids: NamedRect[] = solidRects(floorLayout);
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        expect(solids.filter((solid) => overlaps(solid.rect, nameRoomRect)).map((solid) => solid.name), chestLayout.exitLabel).toEqual([]);
      }
    });

    it("have names that touch no other name of an exit", () => {
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        const touchedChests: ChestWithNameRoom[] = chestsWithNameRoom.filter((other) => other.chestLayout !== chestLayout && overlaps(other.nameRoomRect, nameRoomRect));
        expect(touchedChests.map((other) => other.chestLayout.exitLabel), chestLayout.exitLabel).toEqual([]);
      }
    });

    it("have names that stay inside their factory", () => {
      const factoryRect: Rect = factoryLayoutOf(floorLayout, columnFlow === FactoryFlow.Down ? "From us" : "From clients").rect;
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        expect(right(nameRoomRect), chestLayout.exitLabel).toBeLessThanOrEqual(right(factoryRect));
      }
    });

    it("have names that stay inside the frame of their group", () => {
      const groupRect: Rect = floorLayout.groups.find((group) => contains(group.rect, chestLayouts[0]!.rect))!.rect;
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom.filter((each) => !each.chestLayout.lineKey.startsWith("repairs"))) {
        expect(right(nameRoomRect), chestLayout.exitLabel).toBeLessThanOrEqual(right(groupRect));
      }
    });

    it("leave the texts of the last station their room, above it and below it", () => {
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        const stationRect: Rect = lastStationRectOf(chestLayout.lineKey);
        const distanceToStation: number = columnFlow === FactoryFlow.Down ? chestLayout.rect.y - bottom(stationRect) : stationRect.y - bottom(nameRoomRect);
        expect(distanceToStation, chestLayout.exitLabel).toBeGreaterThanOrEqual(STATION_NAME_ROOM_HEIGHT);
      }
    });

    it("leave the name of the platform its room", () => {
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        const platformRect: Rect = platformRectOf(chestLayout.lineKey);
        const distanceToPlatform: number = columnFlow === FactoryFlow.Down ? platformRect.y - bottom(nameRoomRect) : chestLayout.rect.y - bottom(platformRect);
        expect(distanceToPlatform, chestLayout.exitLabel).toBeGreaterThanOrEqual(PLATFORM_NAME_ROOM_HEIGHT);
      }
    });

    it("stay clear of the tracks with their names", () => {
      const trackGroundRects: Rect[] = floorLayout.tracks.flatMap((track) => sidesOf(track).map(groundOf));
      expect(trackGroundRects.length).toBeGreaterThan(0);
      for (const { chestLayout, nameRoomRect } of chestsWithNameRoom) {
        expect(trackGroundRects.some((groundRect) => overlaps(groundRect, chestLayout.rect) || overlaps(groundRect, nameRoomRect)), chestLayout.exitLabel).toBe(false);
      }
    });
  });

  describe.each([FactoryFlow.Down, FactoryFlow.Up] as const)("a rocket column that flows %s, alone in its factory", (columnFlow) => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = columnFlow === FactoryFlow.Down ? recordedFloors[RecordedFloorName.RocketColumnDownAlone] : recordedFloors[RecordedFloorName.RocketColumnUpAlone];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    it("ends at a large rocket silo", () => {
      expect(floorLayout.silos.map(({ vehicle, small }) => [vehicle, small])).toEqual([[Shipping.Rocket, false]]);
    });

    it("keeps its parts apart inside the floor", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe.each([
    { columnFlow: FactoryFlow.Down, factoryKey: "From us" },
    { columnFlow: FactoryFlow.Up, factoryKey: "From clients" },
  ])("rocket and train columns side by side that flow $columnFlow", ({ factoryKey }) => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketAndTrainColumns];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const { lineKeys }: FactoryLayout = factoryLayoutOf(floorLayout, factoryKey);
    const siloLayouts: SiloLayout[] = floorLayout.silos.filter(({ lineKey }) => lineKeys.includes(lineKey));

    it("end each at what its line ships by", () => {
      expect(siloLayouts.map(({ vehicle }) => vehicle)).toEqual([Shipping.Train, Shipping.Rocket, Shipping.Train, Shipping.Rocket, Shipping.Rocket, Shipping.Rocket]);
    });

    it("end level", () => {
      expect(new Set(siloLayouts.map(({ rect }) => rect.y)).size).toBe(1);
    });

    it("have a wagon stop at the platforms only", () => {
      const { wagonStops }: TrackStop = floorLayout.tracks[0]!.stops.find((stop) => stop.factoryKey === factoryKey)!;
      const platformSiloLayouts: SiloLayout[] = siloLayouts.filter(({ vehicle }) => vehicle === Shipping.Train);
      expect(wagonStops.map(({ centreX: wagonX }) => wagonX)).toEqual(platformSiloLayouts.map(({ rect }) => centreX(rect)));
    });

    it("keep their parts apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("stay clear of the track", () => {
      expectClearOfTracks(floorLayout);
    });
  });

  describe("a factory of columns that all ship by rocket, linked to two others", () => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketColumnsLinked];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const factoryRect: Rect = factoryLayoutOf(floorLayout, "From clients").rect;
    const trackStops: TrackStop[] = floorLayout.tracks.flatMap((track) => track.stops).filter((stop) => stop.factoryKey === "From clients");

    it("has a stop at half its width on each of its tracks", () => {
      expect(trackStops.map(({ at }) => at.x)).toEqual([centreX(factoryRect), centreX(factoryRect)]);
    });

    it("has no wagon stop", () => {
      expect(trackStops.flatMap(({ wagonStops }) => wagonStops)).toEqual([]);
    });

    it("keeps its parts apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });

    it("stays clear of the tracks", () => {
      expectClearOfTracks(floorLayout);
    });
  });

  describe("the columns of two groups", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      line("dev", 3, endsLineDestination),
      byTrain(line("a", 1, endsLineDestination), "By e-mail"),
      byTrain(line("b", 2, endsLineDestination), "By e-mail"),
      byTrain(line("c", 1, endsLineDestination), "From us"),
    ]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const [mailRect, oursRect]: Rect[] = floorLayout.groups.map((group) => group.rect);

    it("stand left to right in the order of the configuration", () => {
      // In the order of the configuration, left to right.
      expect(floorLayout.columns.map((column) => column.lineKey)).toEqual(["a", "b", "c"]);
      const [leftColumnX, middleColumnX, rightColumnX]: number[] = floorLayout.columns.map((column) => column.x);
      expect(leftColumnX!).toBeLessThan(middleColumnX!);
      expect(middleColumnX!).toBeLessThan(rightColumnX!);
    });

    it("stand under the name of their group", () => {
      expect(floorLayout.groups.map((group) => group.name)).toEqual(["By e-mail", "From us"]);
      const inside = (key: string, boxRect: Rect): boolean =>
        stationsOf(floorLayout, key).every((station) => station.rect.x >= boxRect.x && station.rect.x + station.rect.w <= boxRect.x + boxRect.w);
      expect(inside("a", mailRect!) && inside("b", mailRect!)).toBe(true);
      expect(inside("c", oursRect!)).toBe(true);
    });

    it("leave a gap from one group to the next", () => {
      expect(oursRect!.x).toBeGreaterThan(mailRect!.x + mailRect!.w);
    });

    it("keep their parts apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the platforms of one factory", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([
      line("dev", 3, endsLineDestination),
      byTrain(line("a", 1, endsLineDestination), "By e-mail"),
      byTrain(line("b", 3, endsLineDestination), "By e-mail"),
      byTrain(line("c", 2, endsLineDestination), "From us"),
    ]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const platformOf = (key: string): Rect => floorLayout.silos.find((each) => each.lineKey === key)!.rect;
    const platformRects: Rect[] = ["a", "b", "c"].map(platformOf);
    const trackLayout: TrackLayout = floorLayout.tracks[0]!;
    const [, stationTrackStop]: [TrackStop, TrackStop] = trackLayout.stops;
    const factoryRect: Rect = factoryLayoutOf(floorLayout, "From us").rect;

    it("are level, whatever the number of steps", () => {
      // Level, although the lines have one, three and two steps.
      expect(new Set(platformRects.map((platform) => platform.y)).size).toBe(1);
    });

    it("have a wagon stop under each, loaded with what the train carries", () => {
      expect(stationTrackStop.wagonStops).toEqual(platformRects.map((platformRect) => ({ centreX: centreX(platformRect), loadedWorkItemCount: 2 })));
    });

    it("stand above the track, inside the wall", () => {
      expect(stationTrackStop.at.y).toBeGreaterThan(bottom(platformRects[0]!));
      expect(stationTrackStop.at.y).toBeLessThan(bottom(factoryRect));
    });

    it("stand along a track that crosses the whole factory", () => {
      const stationSide: TrackSide = sidesOf(trackLayout).find(({ fromPoint, toPoint }) => fromPoint.y === stationTrackStop.at.y && toPoint.y === stationTrackStop.at.y)!;
      expect(Math.min(stationSide.fromPoint.x, stationSide.toPoint.x)).toBeLessThan(factoryRect.x);
      expect(Math.max(stationSide.fromPoint.x, stationSide.toPoint.x)).toBeGreaterThan(right(factoryRect));
    });

    it("are not given to a line that ships by rocket", () => {
      expect(floorLayout.silos.find((each) => each.lineKey === "dev")!.vehicle).toBe(Shipping.Rocket);
    });
  });

  describe("columns configured before the other lines", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(line("support", 1, endsLineDestination)), line("spec", 1, feeds("dev")), line("dev", 2, endsLineDestination)]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.ore_patches = [
      { name: "mobile", work_item_count: 5000, stray_work_items: [] },
      { name: "web", work_item_count: 5000, stray_work_items: [] },
      { name: "ops", work_item_count: 5000, stray_work_items: [] },
      { name: "docs", work_item_count: 5000, stray_work_items: [] },
    ];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const columnLayout: ColumnLayout = floorLayout.columns[0]!;
    const mainRect: Rect = factoryLayoutOf(floorLayout, "Main").rect;

    it("stand right of the factory in zone column A", () => {
      expect(columnLayout.x).toBeGreaterThan(right(mainRect));
    });

    it("leave the ore in the factory the configuration names", () => {
      for (const ore of floorLayout.ores) {
        expect(contains(mainRect, { x: ore.rect.x, y: ore.rect.y }) && contains(mainRect, { x: right(ore.rect), y: bottom(ore.rect) })).toBe(true);
      }
    });

    it("end at a platform touching their last belt", () => {
      // The platform still touches its last belt, lengthened to reach the track.
      const lastBeltRect: Rect = floorLayout.belts.filter((belt) => belt.lineKey === "support").at(-1)!.rect;
      expect(floorLayout.silos.find((each) => each.lineKey === "support")!.rect.y).toBe(bottom(lastBeltRect));
    });

    it("keep their parts apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("a column that flows up", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(withStorage(line("mail", 2, endsLineDestination)))]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, snapshot(floorConfiguration));
    const storageRect: Rect = floorLayout.storages[0]!.rect;
    const [firstRect, secondRect]: Rect[] = stationsOf(floorLayout, "mail").map((station) => station.rect);
    const platformSiloLayout: SiloLayout = floorLayout.silos[0]!;
    const beltOf = (stepLabel: string | null): BeltLayout => floorLayout.belts.find((belt) => belt.lineKey === "mail" && belt.stepLabel === stepLabel)!;
    const beltLayouts: BeltLayout[] = [beltOf("mail::0"), beltOf("mail::1"), beltOf(null)];
    const axisX: number = centreX(storageRect);

    it("ends at the platform of a train", () => {
      expect(platformSiloLayout.vehicle).toBe(Shipping.Train);
    });

    it("has belts flowing north only", () => {
      expect(beltLayouts.map((belt) => belt.flow)).toEqual([Flow.North, Flow.North, Flow.North]);
    });

    it("stands on one vertical axis", () => {
      for (const rect of [firstRect!, secondRect!, platformSiloLayout.rect, ...beltLayouts.map((belt) => belt.rect)]) {
        expect(centreX(rect)).toBe(axisX);
      }
      expect(floorLayout.columns).toEqual([{ lineKey: "mail", x: axisX, top: platformSiloLayout.rect.y, bottom: bottom(storageRect), left: axisX - 1.5, right: axisX + 3, byEmail: false, flow: FactoryFlow.Up }]);
    });

    it("runs bottom to top, each belt reaching what is above it", () => {
      // Bottom to top, each belt reaching the station or the platform above it.
      expect(bottom(beltLayouts[0]!.rect)).toBe(storageRect.y);
      expect(bottom(firstRect!)).toBe(beltLayouts[0]!.rect.y);
      expect(bottom(beltLayouts[1]!.rect)).toBe(firstRect!.y);
      expect(bottom(secondRect!)).toBe(beltLayouts[1]!.rect.y);
      expect(bottom(beltLayouts[2]!.rect)).toBe(secondRect!.y);
      expect(bottom(platformSiloLayout.rect)).toBe(beltLayouts[2]!.rect.y);
    });

    it("keeps its parts apart inside the floor", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });

  describe("the waiting work items of a column that flows up", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(line("mail", 1, endsLineDestination))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration, () => 5);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const stationRect: Rect = stationsOf(floorLayout, "mail")[0]!.rect;
    const beltRect: Rect = floorLayout.belts.find((each) => each.stepLabel === "mail::0")!.rect;
    const waitingFloorWorkItems: FloorWorkItem[] = floorSnapshot.line_floors[0]!.station_floors[0]!.floor_work_items.filter((each) => each.work_item_place === WorkItemPlace.Waiting);
    const workItemLayoutOf = (id: number): WorkItemLayout => floorLayout.workItems.find((placed) => placed.workItem.work_item_id === id)!;
    const depths: number[] = waitingFloorWorkItems.map((each) => workItemLayoutOf(each.work_item_id).centre.y);

    it("are laid with the work items in work, each in its place", () => {
      expect(floorLayout.workItems).toHaveLength(5);
      expectWorkItemsInPlace(floorLayout);
    });

    it("are piled on the belt under their station", () => {
      for (const depth of depths) {
        expect(depth).toBeGreaterThan(bottom(stationRect));
        expect(depth).toBeLessThan(bottom(beltRect));
      }
    });

    it("are piled with the oldest nearest the station", () => {
      // The oldest waiting item is the highest: nearest the station's entrance.
      expect(Math.min(...depths)).toBe(depths[0]);
      expect(depths[2]!).toBeGreaterThan(depths[0]!);
    });
  });

  it("lays the work items spilled by a column that flows up beside its first belt", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrainUp(withStorage(line("mail", 2, endsLineDestination)))]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.line_floors[0]!.spilled_work_items = [stray(1), stray(2)];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

    const spillRect: Rect = floorLayout.spills[0]!.rect;
    const firstBeltRect: Rect = floorLayout.belts.find((belt) => belt.stepLabel === "mail::0")!.rect;
    expect(spillRect.x).toBeGreaterThanOrEqual(firstBeltRect.x + firstBeltRect.w);
    expect(spillRect.y).toBeGreaterThanOrEqual(firstBeltRect.y);
    expect(bottom(spillRect)).toBeLessThanOrEqual(bottom(firstBeltRect));
    expectNothingOverlaps(floorLayout);
    expectEverythingInside(floorLayout);
  });

  describe("columns that flow up beside columns that flow down", () => {
    const floorConfiguration: FloorConfiguration = floorConfigurationOf([byTrain(line("us", 2, endsLineDestination), "From us"), line("dev", 3, endsLineDestination), byTrainUp(line("mail", 1, endsLineDestination), "By e-mail")]);
    const floorSnapshot: FloorSnapshot = snapshot(floorConfiguration);
    floorSnapshot.ore_patches = [
      { name: "mobile", work_item_count: 5000, stray_work_items: [] },
      { name: "web", work_item_count: 5000, stray_work_items: [] },
    ];
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const columnOf = (key: string): ColumnLayout => floorLayout.columns.find((column) => column.lineKey === key)!;
    const platformOf = (key: string): Rect => floorLayout.silos.find((each) => each.lineKey === key)!.rect;
    const stopsIn = (factoryKey: string): TrackStop[] => floorLayout.tracks.flatMap((track) => track.stops).filter((stop) => stop.factoryKey === factoryKey);

    it("stand above the ones that flow down", () => {
      expect(columnOf("mail").bottom).toBeLessThan(columnOf("us").top);
    });

    it("stand right of the factory in zone column A like them", () => {
      for (const key of ["mail", "us"]) {
        expect(columnOf(key).x).toBeGreaterThan(right(factoryLayoutOf(floorLayout, "Main").rect));
      }
    });

    it("keep their own group", () => {
      expect(floorLayout.groups.map((group) => group.name).sort()).toEqual(["By e-mail", "From us"]);
    });

    it("have a track above their platforms for each factory next to theirs in the chain, one beside the other", () => {
      const trackYs: number[] = stopsIn("From clients").map(({ at }) => at.y).sort((one, other) => one - other);
      expect(trackYs).toHaveLength(2);
      expect(trackYs[1]! - trackYs[0]!).toBe(TRACK_PITCH);
      expect(trackYs[1]! + RAIL_WIDTH / 2).toBeLessThanOrEqual(platformOf("mail").y);
    });

    it("leave the track of the other factory under the platforms of the columns flowing down", () => {
      for (const { at } of stopsIn("From us")) {
        expect(at.y - RAIL_WIDTH / 2).toBeGreaterThanOrEqual(bottom(platformOf("us")));
      }
    });

    it("have a wagon stop at each platform on every track of their factory", () => {
      expect(stopsIn("From clients").map(({ wagonStops }) => wagonStops.map((wagonStop) => wagonStop.centreX))).toEqual([[centreX(platformOf("mail"))], [centreX(platformOf("mail"))]]);
    });

    it("keep their parts apart", () => {
      expectNothingOverlaps(floorLayout);
      expectEverythingInside(floorLayout);
    });
  });
});
