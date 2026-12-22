import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorItem } from "../../api/generated/FloorItem";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { Line } from "../../api/generated/Line";
import type { Silo } from "../../api/generated/Silo";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { StrayItem } from "../../api/generated/StrayItem";
import sampleFactory from "./fixtures/sampleFactory.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { stressSnapshot } from "./fixtures/stressSnapshot";
import { type FloorLayout, layoutFloor } from "./floorLayout";
import { contains, overlaps, type Rect } from "./geometry";

function line(key: string, steps: number, destination: Line["destination"], exits = 0): Line {
  return {
    key,
    name: `Line ${key}`,
    steps: Array.from({ length: steps }, (_, index) => ({
      name: `Step ${index}`,
      label: `${key}::${index}`,
      places: 2,
      expected_days: 2,
      requires: [],
    })),
    exits: Array.from({ length: exits }, (_, index) => ({ name: `Exit ${index}`, label: `${key}::exit-${index}` })),
    storage: null,
    category: null,
    only: null,
    ships_by: "rocket",
    group: null,
    flows: "down",
    parked: [],
    destination,
  };
}

function byTrain(of: Line, group: string | null = null): Line {
  return { ...of, ships_by: "train", group };
}

function byTrainUp(of: Line, group: string | null = null): Line {
  return { ...byTrain(of, group), flows: "up" };
}

/** The line with one parked tank (`Stale`) or two (then `Waiting`). */
function withParked(of: Line, tanks: 1 | 2 = 1): Line {
  const parked = [
    { name: "Stale", label: `${of.key}::stale` },
    { name: "Waiting", label: `${of.key}::waiting` },
  ];
  return { ...of, parked: parked.slice(0, tanks) };
}

function withStorage(of: Line, capacity: number | null = 20): Line {
  return { ...of, storage: { name: "Backlog", label: `${of.key}::backlog`, capacity, priority_prefix: "priority::" } };
}

const feeds = (target: string): Line["destination"] => ({ kind: "feeds", line: target });
const ends: Line["destination"] = { kind: "ends_at", state: "released" };

function factory(lines: Line[]): Factory {
  return { gitlab: { groups: [], projects: [] }, feature_source: { kind: "epic" }, lines, checks: [], clients: [],
    ore: false };
}

let nextId = 1;
function item(place: FloorItem["place"]): FloorItem {
  nextId += 1;
  return {
    work_item_id: nextId,
    iid: nextId,
    project_path: "group/project",
    title: `Item ${nextId}`,
    web_url: "https://gitlab.example/item",
    assignees: [],
    features: [],
    client: null,
    days_in_step: 1,
    expected_days: 2,
    tone: "within",
    schedule: "none",
    warnings: [],
    place,
    merge_requests: [],
  };
}

/** The silo of every line: a rocket loading 2 of its 7 closed items, and one launch of 5. */
const silo: Silo = {
  loading: { title: "", start_date: "2026-11-22", due_date: "2026-12-19", count: 2 },
  loading_items: [],
  launched: [{ title: "", start_date: "2026-10-25", due_date: "2026-11-21", count: 5 }],
  total: 7,
};

/** A snapshot with `held` items at every station (two in work, the rest waiting). */
function snapshot(of: Factory, held: (label: string) => number = () => 0): FloorSnapshot {
  return {
    lines: of.lines.map((each) => ({
      key: each.key,
      stations: each.steps.map((step): StationFloor => {
        const count = held(step.label);
        return {
          step_label: step.label,
          state: count === 0 ? "starved" : "running",
          belt: "moving",
          items: Array.from({ length: count }, (_, index) => item(index < step.places ? "in_work" : "waiting")),
          lacking_requirement: 0,
        };
      }),
      exits: each.exits.map((exit) => ({ label: exit.label, count: 3 })),
      released: each.destination.kind === "ends_at" ? 7 : 0,
      silo,
      spilled: [],
      parked: each.parked.map((tank) => ({ ...tank, items: [] })),
      storage: each.storage
        ? { name: each.storage.name, label: each.storage.label, capacity: each.storage.capacity, count: 5, overflowing: false, items: [] }
        : null,
    })),
    features: [],
    released: 7,
    open: 0,
    parked: 0,
    off_floor: 0,
    ore: [],
  };
}

function solidRects(layout: FloorLayout): { name: string; rect: Rect }[] {
  return [
    ...layout.stations.map((station) => ({ name: `station ${station.step.label}`, rect: station.rect })),
    ...layout.belts.map((belt, index) => ({ name: `belt ${index} of ${belt.lineKey}`, rect: belt.rect })),
    ...layout.mergers.map((merger) => ({ name: `merger into ${merger.intoLineKey}`, rect: merger.rect })),
    ...layout.chests.map((chest) => ({ name: `chest ${chest.label} of ${chest.lineKey}`, rect: chest.rect })),
    ...layout.silos.map((each) => ({ name: `silo of ${each.lineKey}`, rect: each.rect })),
    ...layout.spills.map((each) => ({ name: `spill of ${each.lineKey}`, rect: each.rect })),
    ...layout.parkedTanks.map((each) => ({ name: `parked tank of ${each.lineKey}`, rect: each.rect })),
    ...layout.ores.map((each) => ({ name: `ore ${each.patch.name}`, rect: each.rect })),
    ...layout.storages.map((storage) => ({ name: `storage of ${storage.lineKey}`, rect: storage.rect })),
    ...layout.junctions
      .filter((junction) => junction.kind === "corner")
      .map((junction) => ({ name: `corner into ${junction.lineKey}`, rect: junction.rect })),
  ];
}

function expectNothingOverlaps(layout: FloorLayout): void {
  const rects = solidRects(layout);
  for (let a = 0; a < rects.length; a += 1) {
    for (let b = a + 1; b < rects.length; b += 1) {
      expect(overlaps(rects[a]!.rect, rects[b]!.rect), `${rects[a]!.name} overlaps ${rects[b]!.name}`).toBe(false);
    }
  }
}

function expectEverythingInside(layout: FloorLayout): void {
  for (const { name, rect } of solidRects(layout)) {
    expect(rect.x, name).toBeGreaterThanOrEqual(0);
    expect(rect.y, name).toBeGreaterThanOrEqual(0);
    expect(rect.x + rect.w, name).toBeLessThanOrEqual(layout.width);
    expect(rect.y + rect.h, name).toBeLessThanOrEqual(layout.height);
  }
}

/** Every item sits on the belt before its station or inside its station. */
function expectItemsInPlace(layout: FloorLayout): void {
  for (const placed of layout.items) {
    const station = layout.stations.find((candidate) => candidate.step.label === placed.stepLabel)!;
    const belt = layout.belts.find((candidate) => candidate.stepLabel === placed.stepLabel)!;
    const home = placed.on === "station" ? station.rect : belt.rect;
    expect(contains(home, placed.centre), `item ${placed.item.iid} on ${placed.on} of ${placed.stepLabel}`).toBe(true);
  }
}

function stationsOf(layout: FloorLayout, lineKey: string) {
  return layout.stations.filter((station) => station.lineKey === lineKey);
}

function rowOf(layout: FloorLayout, lineKey: string): number {
  const station = stationsOf(layout, lineKey)[0]!;
  return station.rect.y + station.rect.h / 2;
}

describe("layoutFloor", () => {
  it("lays a single line left to right: belt, station, belt, station, then the rocket silo", () => {
    const single = factory([line("dev", 3, ends)]);
    const layout = layoutFloor(single, snapshot(single, () => 3));

    const stations = stationsOf(layout, "dev");
    expect(stations.map((station) => station.step.label)).toEqual(["dev::0", "dev::1", "dev::2"]);
    for (let index = 1; index < stations.length; index += 1) {
      expect(stations[index]!.rect.x).toBeGreaterThan(stations[index - 1]!.rect.x + stations[index - 1]!.rect.w);
    }
    for (const station of stations) {
      const belt = layout.belts.find((candidate) => candidate.stepLabel === station.step.label)!;
      expect(belt.rect.x + belt.rect.w).toBe(station.rect.x);
    }
    expect(layout.mergers).toEqual([]);
    expect(layout.silos).toHaveLength(1);
    const end = layout.silos[0]!;
    expect(end.lineKey).toBe("dev");
    expect(end.label).toBe("released");
    expect(end.released).toBe(7);
    expect(end.silo).toEqual(silo);
    expect(end.rect.x).toBeGreaterThan(stations[2]!.rect.x + stations[2]!.rect.w);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
    expectItemsInPlace(layout);
  });

  it("stacks three levels of feeders to the left of the lines they feed, joined by mergers", () => {
    // spec -> design -> dev, ops -> dev, idea -> spec; dev ends.
    const deep = factory([
      line("idea", 1, feeds("spec")),
      line("spec", 2, feeds("design"), 1),
      line("design", 2, feeds("dev")),
      line("ops", 1, feeds("dev"), 2),
      line("dev", 3, ends),
    ]);
    const layout = layoutFloor(deep, snapshot(deep, () => 4));

    const leftOf = (lineKey: string) => Math.min(...stationsOf(layout, lineKey).map((station) => station.rect.x));
    const rightOf = (lineKey: string) =>
      Math.max(...stationsOf(layout, lineKey).map((station) => station.rect.x + station.rect.w));
    expect(rightOf("idea")).toBeLessThan(leftOf("spec"));
    expect(rightOf("spec")).toBeLessThan(leftOf("design"));
    expect(rightOf("design")).toBeLessThan(leftOf("dev"));
    expect(rightOf("ops")).toBeLessThan(leftOf("dev"));

    expect(layout.mergers.map((merger) => merger.intoLineKey).sort()).toEqual(["design", "dev", "spec"]);
    const intoDev = layout.mergers.find((merger) => merger.intoLineKey === "dev")!;
    expect(intoDev.rect.y + intoDev.rect.h / 2).toBe(rowOf(layout, "dev"));
    const devIntake = layout.belts.find((belt) => belt.stepLabel === "dev::0")!;
    expect(devIntake.rect.x).toBe(intoDev.rect.x + intoDev.rect.w);

    // The feeders of dev are in different rows, dev sits between them.
    expect(rowOf(layout, "design")).toBeLessThan(rowOf(layout, "ops"));
    expect(rowOf(layout, "dev")).toBeGreaterThanOrEqual(rowOf(layout, "design"));
    expect(rowOf(layout, "dev")).toBeLessThanOrEqual(rowOf(layout, "ops"));

    // Each feeder's last belt ends at the merger column of the line it feeds.
    for (const feeder of ["design", "ops"]) {
      const outBelt = layout.belts.filter((belt) => belt.lineKey === feeder && belt.stepLabel === null).at(-1)!;
      expect(outBelt.rect.x + outBelt.rect.w).toBe(intoDev.rect.x);
    }
    // Collector belts join the rows of the feeders to the merger.
    const collectors = layout.belts.filter((belt) => belt.lineKey === "dev" && belt.flow !== "east");
    expect(collectors.map((belt) => belt.flow).sort()).toEqual(["north", "south"]);
    // The outermost feeders turn onto them through corners; the merger takes them in from both sides.
    const corners = layout.junctions.filter((junction) => junction.lineKey === "dev" && junction.kind === "corner");
    expect(corners.map((corner) => corner.turn).sort()).toEqual(["north", "south"]);
    for (const corner of corners) {
      expect(corner.rect.x).toBe(intoDev.rect.x);
    }
    expect(intoDev.inlets).toEqual(["north", "south"]);

    expect(layout.chests).toHaveLength(3);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
    expectItemsInPlace(layout);
  });

  it("puts every line of a factory with two separate flows on the floor", () => {
    const two = factory([line("a", 1, feeds("b")), line("b", 1, ends), line("c", 2, ends)]);
    const layout = layoutFloor(two, snapshot(two, () => 1));
    expect(new Set(layout.stations.map((station) => station.lineKey))).toEqual(new Set(["a", "b", "c"]));
    expect(rowOf(layout, "c")).toBeGreaterThan(rowOf(layout, "b"));
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("lays out the sample floor of the example configuration without overlaps", () => {
    const layout = layoutFloor(sampleFactory as Factory, sampleFloor as FloorSnapshot);
    expect(layout.stations).toHaveLength(10);
    const onFloor = (sampleFloor as FloorSnapshot).lines.flatMap((each) => each.stations.flatMap((s) => s.items));
    expect(layout.items).toHaveLength(onFloor.length);
    expect(layout.mergers).toHaveLength(1);
    // Technical requirements meet development head on; the two other feeders come in through corners.
    expect(layout.mergers[0]!.inlets).toEqual(["north", "west", "south"]);
    expect(layout.junctions.map((junction) => junction.kind)).toEqual(["corner", "corner"]);
    expect(layout.rows.map((row) => row.lineKey)).toEqual(["functional", "technical", "bugs", "development"]);
    expect(layout.storages.map((storage) => [storage.lineKey, storage.storage.count > 0])).toEqual([["development", true]]);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
    expectItemsInPlace(layout);
  });

  it("puts a line's storage tank on its row after the merger, right before its first belt", () => {
    const fed = factory([line("spec", 1, feeds("dev")), line("ops", 1, feeds("dev")), withStorage(line("dev", 2, ends))]);
    const layout = layoutFloor(fed, snapshot(fed, () => 3));
    expect(layout.storages).toHaveLength(1);
    const tank = layout.storages[0]!;
    expect(tank.lineKey).toBe("dev");
    expect(tank.storage.count).toBe(5);
    const merger = layout.mergers.find((each) => each.intoLineKey === "dev")!;
    expect(tank.rect.x).toBe(merger.rect.x + merger.rect.w);
    expect(tank.rect.y + tank.rect.h / 2).toBe(rowOf(layout, "dev"));
    const intake = layout.belts.find((belt) => belt.stepLabel === "dev::0")!;
    expect(intake.rect.x).toBe(tank.rect.x + tank.rect.w);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
    expectItemsInPlace(layout);
  });

  it("draws an empty tank for a configured storage the snapshot does not mention", () => {
    const single = factory([withStorage(line("dev", 1, ends), null)]);
    const floor = snapshot(single);
    floor.lines[0]!.storage = null;
    const tank = layoutFloor(single, floor).storages[0]!;
    expect(tank.storage).toEqual({ name: "Backlog", label: "dev::backlog", capacity: null, count: 0, overflowing: false, items: [] });
  });

  it("gives each line that ends its own silo with its own released count and rockets", () => {
    const two = factory([line("a", 1, ends), line("b", 1, ends)]);
    const floor = snapshot(two, () => 1);
    floor.lines[0]!.released = 2;
    floor.lines[1]!.released = 5;
    floor.lines[1]!.silo = { loading: null, loading_items: [], launched: [], total: 5 };
    const layout = layoutFloor(two, floor);
    expect(layout.silos.map((each) => [each.lineKey, each.released, each.silo.loading?.count ?? null])).toEqual([
      ["a", 2, 2],
      ["b", 5, null],
    ]);
  });

  it("gives a line that feeds another a small silo beside its last station, after its exit chests", () => {
    const chain = factory([line("spec", 2, feeds("dev"), 1), line("dev", 1, ends)]);
    const floor = snapshot(chain, () => 3);
    floor.lines[0]!.silo = { ...silo, total: 4 };
    const layout = layoutFloor(chain, floor);

    expect(layout.silos.map((each) => [each.lineKey, each.small])).toEqual([
      ["spec", true],
      ["dev", false],
    ]);
    const small = layout.silos[0]!;
    expect(small.released).toBe(4);
    expect(small.silo.loading?.count).toBe(2);
    const lastStation = stationsOf(layout, "spec")[1]!;
    const exit = layout.chests.find((chest) => chest.lineKey === "spec")!;
    const row = layout.rows.find((each) => each.lineKey === "spec")!;
    expect(small.rect.x).toBeGreaterThan(exit.rect.x + exit.rect.w);
    expect(small.rect.x).toBeGreaterThan(lastStation.rect.x + lastStation.rect.w);
    expect(small.rect.x + small.rect.w).toBeLessThanOrEqual(row.endX);
    expect(small.rect.y).toBeGreaterThan(row.y);
    expect(small.rect.w).toBeLessThan(layout.silos[1]!.rect.w);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  function stray(id: number): StrayItem {
    return {
      work_item_id: id,
      iid: id,
      project_path: "group/project",
      title: `Stray ${id}`,
      web_url: "https://gitlab.example/stray",
      assignees: [],
      features: [],
      client: null,
      labels: [],
      updated_at: "2026-11-03T09:00:00Z",
    };
  }

  it("lays the items spilled by a line below its first belt, and nothing for a line that spilled none", () => {
    const chain = factory([line("spec", 1, feeds("dev"), 1), withStorage(line("dev", 2, ends))]);
    const floor = snapshot(chain, () => 3);
    floor.lines[1]!.spilled = [stray(1), stray(2)];
    const layout = layoutFloor(chain, floor);

    expect(layout.spills.map((each) => [each.lineKey, each.items.length])).toEqual([["dev", 2]]);
    const spill = layout.spills[0]!;
    const firstBelt = layout.belts.find((belt) => belt.stepLabel === "dev::0")!;
    expect(spill.rect.x).toBe(firstBelt.rect.x);
    expect(spill.rect.x + spill.rect.w).toBeLessThanOrEqual(firstBelt.rect.x + firstBelt.rect.w);
    expect(spill.rect.y).toBeGreaterThan(firstBelt.rect.y + firstBelt.rect.h);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("lays the parked tank of a line under its storage, and none for a line that parked nothing", () => {
    const of = factory([withParked(line("spec", 1, feeds("dev"))), withParked(withStorage(line("dev", 2, ends)))]);
    const floor = snapshot(of);
    floor.lines[1]!.parked[0]!.items = [stray(1), stray(2), stray(3)];
    const layout = layoutFloor(of, floor);

    expect(layout.parkedTanks.map((each) => [each.lineKey, each.name, each.items.length])).toEqual([["dev", "Stale", 3]]);
    const tank = layout.parkedTanks[0]!.rect;
    const storage = layout.storages[0]!.rect;
    expect(tank.x).toBeGreaterThanOrEqual(storage.x);
    expect(tank.x + tank.w).toBeLessThanOrEqual(storage.x + storage.w);
    expect(tank.y).toBeGreaterThanOrEqual(storage.y + storage.h);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("lays two parked tanks of a line side by side under its storage, clear of its spilled items", () => {
    const of = factory([withParked(withStorage(line("dev", 2, ends)), 2)]);
    const floor = snapshot(of);
    floor.lines[0]!.parked[0]!.items = [stray(1)];
    floor.lines[0]!.parked[1]!.items = [stray(2), stray(3)];
    floor.lines[0]!.spilled = [stray(4)];
    const layout = layoutFloor(of, floor);

    expect(layout.parkedTanks.map((each) => [each.name, each.label, each.tone, each.items.length])).toEqual([
      ["Stale", "dev::stale", 0, 1],
      ["Waiting", "dev::waiting", 1, 2],
    ]);
    const [first, second] = layout.parkedTanks.map((each) => each.rect);
    const storage = layout.storages[0]!.rect;
    expect(first!.y).toBe(second!.y);
    expect(first!.x).toBeGreaterThanOrEqual(storage.x);
    expect(second!.x).toBeGreaterThanOrEqual(first!.x + first!.w);
    expect(second!.x + second!.w).toBeLessThanOrEqual(storage.x + storage.w);
    expect(first!.y).toBeGreaterThanOrEqual(storage.y + storage.h);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("puts the ore patches on a strip left of every line, the largest count the largest patch", () => {
    const chain = factory([line("spec", 1, feeds("dev")), line("dev", 2, ends)]);
    const floor = snapshot(chain, () => 3);
    const without = layoutFloor(chain, floor);
    floor.ore = [
      { name: "support", count: 193, items: [] },
      { name: "No category", count: 120, items: [] },
      { name: "prospection", count: 14, items: [] },
      { name: "dag", count: 1, items: [] },
      { name: "huge", count: 5000, items: [] },
    ];
    const layout = layoutFloor(chain, floor);

    expect(layout.ores.map((each) => each.patch.name)).toEqual(["support", "No category", "prospection", "dag", "huge"]);
    const sides = layout.ores.map((each) => each.rect.w);
    expect(sides[0]!).toBeGreaterThan(sides[1]!);
    expect(sides[1]!).toBeGreaterThan(sides[2]!);
    expect(sides[2]!).toBeGreaterThan(sides[3]!);
    // The side stops growing, so a huge patch stays inside the strip.
    expect(sides[4]!).toBe(5);
    for (const ore of layout.ores) {
      expect(ore.rect.w).toBe(ore.rect.h);
      for (const row of layout.rows) {
        expect(ore.rect.x + ore.rect.w, `ore ${ore.patch.name} left of line ${row.lineKey}`).toBeLessThan(row.startX);
      }
    }
    // The lines are moved right by the strip, not squeezed.
    expect(layout.width).toBeGreaterThan(without.width);
    expect(layout.rows[0]!.endX - layout.rows[0]!.startX).toBe(without.rows[0]!.endX - without.rows[0]!.startX);
    expect(without.ores).toEqual([]);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
    expectItemsInPlace(layout);
  });

  it("joins a middle feeder that is not level with the merger through a side inlet", () => {
    const four = factory([
      line("a", 1, feeds("dev")),
      line("b", 1, feeds("dev")),
      line("c", 1, feeds("dev")),
      line("d", 1, feeds("dev")),
      line("dev", 1, ends),
    ]);
    const layout = layoutFloor(four, snapshot(four, () => 1));
    expect(layout.junctions.map((junction) => junction.kind).sort()).toEqual(["corner", "corner", "tee", "tee"]);
    const tees = layout.junctions.filter((junction) => junction.kind === "tee");
    for (const tee of tees) {
      const collector = layout.belts.find((belt) => belt.flow !== "east" && contains(belt.rect, { x: tee.rect.x + 0.5, y: tee.rect.y + 0.5 }));
      expect(collector?.flow).toBe(tee.turn);
    }
    expectNothingOverlaps(layout);
  });

  it("lays out a floor crowded with 300 items quickly, every shown item in place", () => {
    const crowded = stressSnapshot(sampleFactory as Factory, 300);
    const started = performance.now();
    const layout = layoutFloor(sampleFactory as Factory, crowded);
    expect(performance.now() - started).toBeLessThan(50);
    const overflow = layout.belts.reduce((sum, belt) => sum + (belt.overflow?.count ?? 0), 0);
    const inWork = crowded.lines.flatMap((each) => each.stations).flatMap((station) => station.items);
    expect(layout.items.length + overflow).toBe(inWork.length);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
    expectItemsInPlace(layout);
  });

  it("shows a count instead of the items that do not fit on a belt", () => {
    const single = factory([line("dev", 1, ends)]);
    const layout = layoutFloor(single, snapshot(single, () => 60));
    const belt = layout.belts.find((candidate) => candidate.stepLabel === "dev::0")!;
    const onBelt = layout.items.filter((placed) => placed.on === "belt").length;
    expect(belt.overflow).not.toBeNull();
    expect(onBelt + belt.overflow!.count).toBe(58);
    expect(contains(belt.rect, belt.overflow!.at)).toBe(true);
    expectItemsInPlace(layout);
  });

  it("piles the oldest waiting item nearest the station entrance", () => {
    const single = factory([line("dev", 1, ends)]);
    const floor = snapshot(single, () => 6);
    const layout = layoutFloor(single, floor);
    const waiting = floor.lines[0]!.stations[0]!.items.filter((each) => each.place === "waiting");
    const xOf = (id: number) => layout.items.find((placed) => placed.item.work_item_id === id)!.centre.x;
    expect(xOf(waiting[0]!.work_item_id)).toBeGreaterThan(xOf(waiting[3]!.work_item_id));
  });

  const centreX = (rect: Rect) => rect.x + rect.w / 2;
  const bottom = (rect: Rect) => rect.y + rect.h;

  it("lays a line that ships by train top to bottom as a column: storage, belt, station, belt, station, belt, platform", () => {
    const of = factory([byTrain(withStorage(line("support", 2, ends)))]);
    const layout = layoutFloor(of, snapshot(of));

    const storage = layout.storages[0]!.rect;
    const [first, second] = stationsOf(layout, "support").map((station) => station.rect);
    const platform = layout.silos[0]!;
    const belts = layout.belts.filter((belt) => belt.lineKey === "support");
    expect(platform.vehicle).toBe("train");
    expect(platform.silo).toEqual(silo);
    expect(belts.map((belt) => [belt.flow, belt.stepLabel])).toEqual([
      ["south", "support::0"],
      ["south", "support::1"],
      ["south", null],
    ]);

    // Everything is on one vertical axis.
    const axis = centreX(storage);
    for (const rect of [first!, second!, platform.rect, ...belts.map((belt) => belt.rect)]) {
      expect(centreX(rect)).toBe(axis);
    }
    expect(layout.columns).toEqual([{ lineKey: "support", x: axis, top: storage.y, bottom: bottom(platform.rect), byEmail: false, flow: "down" }]);
    // The line runs across no row.
    expect(layout.rows).toEqual([]);

    // Top to bottom, each belt reaching the station or the platform under it.
    expect(belts[0]!.rect.y).toBe(bottom(storage));
    expect(first!.y).toBe(bottom(belts[0]!.rect));
    expect(belts[1]!.rect.y).toBe(bottom(first!));
    expect(second!.y).toBe(bottom(belts[1]!.rect));
    expect(belts[2]!.rect.y).toBe(bottom(second!));
    expect(platform.rect.y).toBe(bottom(belts[2]!.rect));
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("piles the waiting items of a column on the belt above their station, the oldest nearest, and puts the others in its places", () => {
    const of = factory([byTrain(line("support", 1, ends))]);
    const floor = snapshot(of, () => 5);
    const layout = layoutFloor(of, floor);

    const station = stationsOf(layout, "support")[0]!.rect;
    const belt = layout.belts.find((each) => each.stepLabel === "support::0")!.rect;
    const waiting = floor.lines[0]!.stations[0]!.items.filter((each) => each.place === "waiting");
    const spotOf = (id: number) => layout.items.find((placed) => placed.item.work_item_id === id)!;
    expect(layout.items).toHaveLength(5);
    expectItemsInPlace(layout);
    for (const each of waiting) {
      expect(spotOf(each.work_item_id).on).toBe("belt");
      expect(spotOf(each.work_item_id).centre.y).toBeLessThan(station.y);
      expect(spotOf(each.work_item_id).centre.y).toBeGreaterThan(belt.y);
    }
    // The oldest waiting item is the lowest: nearest the station's entrance.
    const depths = waiting.map((each) => spotOf(each.work_item_id).centre.y);
    expect(Math.max(...depths)).toBe(depths[0]);
    expect(depths[2]!).toBeLessThan(depths[0]!);
  });

  it("lays the items spilled by a column beside its first belt", () => {
    const of = factory([byTrain(withStorage(line("support", 2, ends)))]);
    const floor = snapshot(of);
    floor.lines[0]!.spilled = [stray(1), stray(2)];
    const layout = layoutFloor(of, floor);

    const spill = layout.spills[0]!;
    const firstBelt = layout.belts.find((belt) => belt.stepLabel === "support::0")!.rect;
    expect([spill.lineKey, spill.items.length]).toEqual(["support", 2]);
    expect(spill.rect.x).toBeGreaterThanOrEqual(firstBelt.x + firstBelt.w);
    expect(spill.rect.y).toBeGreaterThanOrEqual(firstBelt.y);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("stands the parked tank of a column beside its storage, level with it, the next column further right", () => {
    const of = factory([
      byTrain(withParked(withStorage(line("support", 2, ends)))),
      byTrain(withParked(withStorage(line("other", 2, ends)))),
    ]);
    const floor = snapshot(of);
    floor.lines[0]!.parked[0]!.items = [stray(1), stray(2)];
    floor.lines[0]!.spilled = [stray(3)];
    const layout = layoutFloor(of, floor);

    expect(layout.parkedTanks.map((each) => [each.lineKey, each.items.length])).toEqual([["support", 2]]);
    const tank = layout.parkedTanks[0]!.rect;
    const [storage, nextStorage] = layout.storages.map((each) => each.rect);
    expect(tank.x).toBeGreaterThanOrEqual(storage!.x + storage!.w);
    expect(tank.y).toBeGreaterThanOrEqual(storage!.y);
    expect(bottom(tank)).toBeLessThanOrEqual(bottom(storage!));
    expect(nextStorage!.x).toBeGreaterThanOrEqual(tank.x + tank.w);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("stands two parked tanks of a column one above the other beside its storage", () => {
    for (const column of [byTrain, byTrainUp]) {
      const of = factory([column(withParked(withStorage(line("support", 2, ends)), 2)), column(withStorage(line("other", 2, ends)))]);
      const floor = snapshot(of);
      floor.lines[0]!.parked[0]!.items = [stray(1)];
      floor.lines[0]!.parked[1]!.items = [stray(2)];
      floor.lines[0]!.spilled = [stray(3)];
      const layout = layoutFloor(of, floor);

      expect(layout.parkedTanks.map((each) => [each.label, each.tone])).toEqual([
        ["support::stale", 0],
        ["support::waiting", 1],
      ]);
      const [first, second] = layout.parkedTanks.map((each) => each.rect);
      const [storage, nextStorage] = layout.storages.map((each) => each.rect);
      expect(first!.x).toBeGreaterThanOrEqual(storage!.x + storage!.w);
      expect(second!.x).toBe(first!.x);
      expect(first!.y).toBeGreaterThanOrEqual(storage!.y);
      expect(second!.y).toBeGreaterThanOrEqual(bottom(first!));
      expect(bottom(second!)).toBeLessThanOrEqual(bottom(storage!));
      expect(nextStorage!.x).toBeGreaterThanOrEqual(first!.x + first!.w);
      expectNothingOverlaps(layout);
      expectEverythingInside(layout);
    }
  });

  it("draws no tank for a parked tank holding nothing, the other standing where a lone tank does", () => {
    const lone = factory([byTrain(withParked(withStorage(line("support", 2, ends))))]);
    const loneFloor = snapshot(lone);
    loneFloor.lines[0]!.parked[0]!.items = [stray(1)];
    const two = factory([byTrain(withParked(withStorage(line("support", 2, ends)), 2))]);
    const twoFloor = snapshot(two);
    twoFloor.lines[0]!.parked[1]!.items = [stray(1)];

    const tanks = layoutFloor(two, twoFloor).parkedTanks;
    expect(tanks.map((each) => [each.label, each.tone])).toEqual([["support::waiting", 1]]);
    expect(tanks[0]!.rect).toEqual(layoutFloor(lone, loneFloor).parkedTanks[0]!.rect);
  });

  it("stands the parked tank of a column that flows up beside its storage too", () => {
    const of = factory([byTrainUp(withParked(withStorage(line("mail", 2, ends))))]);
    const floor = snapshot(of);
    floor.lines[0]!.parked[0]!.items = [stray(1)];
    floor.lines[0]!.spilled = [stray(2)];
    const layout = layoutFloor(of, floor);

    const tank = layout.parkedTanks[0]!.rect;
    const storage = layout.storages[0]!.rect;
    expect(tank.x).toBeGreaterThanOrEqual(storage.x + storage.w);
    expect(tank.y).toBeGreaterThanOrEqual(storage.y);
    expect(bottom(tank)).toBeLessThanOrEqual(bottom(storage));
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("stands the columns of a group side by side under its name, and two groups as two blocks with a gap", () => {
    const of = factory([
      line("dev", 3, ends),
      byTrain(line("a", 1, ends), "By e-mail"),
      byTrain(line("b", 2, ends), "By e-mail"),
      byTrain(line("c", 1, ends), "From us"),
    ]);
    const layout = layoutFloor(of, snapshot(of));

    // In the order of the configuration, left to right.
    expect(layout.columns.map((column) => column.lineKey)).toEqual(["a", "b", "c"]);
    const [a, b, c] = layout.columns.map((column) => column.x);
    expect(a!).toBeLessThan(b!);
    expect(b!).toBeLessThan(c!);

    expect(layout.groups.map((group) => group.name)).toEqual(["By e-mail", "From us"]);
    const [mail, ours] = layout.groups.map((group) => group.rect);
    const inside = (key: string, box: Rect) =>
      stationsOf(layout, key).every((station) => station.rect.x >= box.x && station.rect.x + station.rect.w <= box.x + box.w);
    expect(inside("a", mail!) && inside("b", mail!)).toBe(true);
    expect(inside("c", ours!)).toBe(true);
    expect(ours!.x).toBeGreaterThan(mail!.x + mail!.w);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("puts every platform level on one track that crosses the whole floor, a wagon stop under each platform", () => {
    const of = factory([
      line("dev", 3, ends),
      byTrain(line("a", 1, ends), "By e-mail"),
      byTrain(line("b", 3, ends), "By e-mail"),
      byTrain(line("c", 2, ends), "From us"),
    ]);
    const layout = layoutFloor(of, snapshot(of));
    const platformOf = (key: string) => layout.silos.find((each) => each.lineKey === key)!.rect;
    const platforms = ["a", "b", "c"].map(platformOf);

    // Level, although the lines have one, three and two steps.
    expect(new Set(platforms.map((platform) => platform.y)).size).toBe(1);
    expect(layout.rails).toHaveLength(1);
    const rail = layout.rails[0]!;
    expect(rail.lineKeys).toEqual(["a", "b", "c"]);
    expect(rail.stops.map((stop) => stop.x)).toEqual(platforms.map(centreX));
    expect(rail.stops.map((stop) => stop.loaded)).toEqual([2, 2, 2]);
    expect(rail.rect.y).toBeGreaterThanOrEqual(bottom(platforms[0]!));
    expect(rail.rect.x).toBeLessThanOrEqual(0);
    expect(rail.rect.x + rail.rect.w).toBeGreaterThanOrEqual(layout.width);
    expect(bottom(rail.rect)).toBeLessThanOrEqual(layout.height);
    expect(layout.silos.find((each) => each.lineKey === "dev")!.vehicle).toBe("rocket");
    // Nothing is under the track.
    expect(solidRects(layout).filter((solid) => overlaps(solid.rect, rail.rect))).toEqual([]);
  });

  it("lays the columns under every line that ships by rocket and under the ore, wherever they are in the configuration", () => {
    const of = factory([byTrain(line("support", 1, ends)), line("spec", 1, feeds("dev")), line("dev", 2, ends)]);
    const floor = snapshot(of);
    floor.ore = [
      { name: "mobile", count: 5000, items: [] },
      { name: "web", count: 5000, items: [] },
      { name: "ops", count: 5000, items: [] },
      { name: "docs", count: 5000, items: [] },
    ];
    const layout = layoutFloor(of, floor);

    const column = layout.columns[0]!;
    for (const row of layout.rows) {
      expect(column.top).toBeGreaterThan(row.y);
    }
    const rail = layout.rails[0]!.rect;
    for (const ore of layout.ores) {
      expect(rail.y).toBeGreaterThanOrEqual(bottom(ore.rect));
    }
    // The platform still touches its last belt, lengthened to reach the track.
    const lastBelt = layout.belts.filter((belt) => belt.lineKey === "support").at(-1)!.rect;
    expect(layout.silos.find((each) => each.lineKey === "support")!.rect.y).toBe(bottom(lastBelt));
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("lays a column that flows up bottom to top: storage, belt, station, belt, station, belt, platform on top", () => {
    const of = factory([byTrainUp(withStorage(line("mail", 2, ends)))]);
    const layout = layoutFloor(of, snapshot(of));

    const storage = layout.storages[0]!.rect;
    const [first, second] = stationsOf(layout, "mail").map((station) => station.rect);
    const platform = layout.silos[0]!;
    const beltOf = (stepLabel: string | null) => layout.belts.find((belt) => belt.lineKey === "mail" && belt.stepLabel === stepLabel)!;
    const belts = [beltOf("mail::0"), beltOf("mail::1"), beltOf(null)];
    expect(platform.vehicle).toBe("train");
    expect(belts.map((belt) => belt.flow)).toEqual(["north", "north", "north"]);

    const axis = centreX(storage);
    for (const rect of [first!, second!, platform.rect, ...belts.map((belt) => belt.rect)]) {
      expect(centreX(rect)).toBe(axis);
    }
    expect(layout.columns).toEqual([{ lineKey: "mail", x: axis, top: platform.rect.y, bottom: bottom(storage), byEmail: false, flow: "up" }]);

    // Bottom to top, each belt reaching the station or the platform above it.
    expect(bottom(belts[0]!.rect)).toBe(storage.y);
    expect(bottom(first!)).toBe(belts[0]!.rect.y);
    expect(bottom(belts[1]!.rect)).toBe(first!.y);
    expect(bottom(second!)).toBe(belts[1]!.rect.y);
    expect(bottom(belts[2]!.rect)).toBe(second!.y);
    expect(bottom(platform.rect)).toBe(belts[2]!.rect.y);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("piles the waiting items of a column that flows up under their station, the oldest nearest", () => {
    const of = factory([byTrainUp(line("mail", 1, ends))]);
    const floor = snapshot(of, () => 5);
    const layout = layoutFloor(of, floor);

    const station = stationsOf(layout, "mail")[0]!.rect;
    const belt = layout.belts.find((each) => each.stepLabel === "mail::0")!.rect;
    const waiting = floor.lines[0]!.stations[0]!.items.filter((each) => each.place === "waiting");
    const spotOf = (id: number) => layout.items.find((placed) => placed.item.work_item_id === id)!;
    expect(layout.items).toHaveLength(5);
    expectItemsInPlace(layout);
    const depths = waiting.map((each) => spotOf(each.work_item_id).centre.y);
    for (const depth of depths) {
      expect(depth).toBeGreaterThan(bottom(station));
      expect(depth).toBeLessThan(bottom(belt));
    }
    // The oldest waiting item is the highest: nearest the station's entrance.
    expect(Math.min(...depths)).toBe(depths[0]);
    expect(depths[2]!).toBeGreaterThan(depths[0]!);
  });

  it("lays the items spilled by a column that flows up beside its first belt", () => {
    const of = factory([byTrainUp(withStorage(line("mail", 2, ends)))]);
    const floor = snapshot(of);
    floor.lines[0]!.spilled = [stray(1), stray(2)];
    const layout = layoutFloor(of, floor);

    const spill = layout.spills[0]!.rect;
    const firstBelt = layout.belts.find((belt) => belt.stepLabel === "mail::0")!.rect;
    expect(spill.x).toBeGreaterThanOrEqual(firstBelt.x + firstBelt.w);
    expect(spill.y).toBeGreaterThanOrEqual(firstBelt.y);
    expect(bottom(spill)).toBeLessThanOrEqual(bottom(firstBelt));
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("puts the columns that flow up above the other lines on a track of their own, and the ones that flow down below", () => {
    const of = factory([byTrain(line("us", 2, ends), "From us"), line("dev", 3, ends), byTrainUp(line("mail", 1, ends), "By e-mail")]);
    const floor = snapshot(of);
    floor.ore = [
      { name: "mobile", count: 5000, items: [] },
      { name: "web", count: 5000, items: [] },
    ];
    const layout = layoutFloor(of, floor);

    const columnOf = (key: string) => layout.columns.find((column) => column.lineKey === key)!;
    for (const row of layout.rows) {
      expect(columnOf("mail").bottom).toBeLessThan(row.y);
      expect(columnOf("us").top).toBeGreaterThan(row.y);
    }
    expect(layout.groups.map((group) => group.name).sort()).toEqual(["By e-mail", "From us"]);

    // Two tracks: one above the platforms of the columns flowing up, one under the others.
    const platformOf = (key: string) => layout.silos.find((each) => each.lineKey === key)!.rect;
    expect(layout.rails.map((rail) => rail.side).sort()).toEqual(["bottom", "top"]);
    const above = layout.rails.find((rail) => rail.side === "top")!;
    const below = layout.rails.find((rail) => rail.side === "bottom")!;
    expect([above.lineKeys, below.lineKeys]).toEqual([["mail"], ["us"]]);
    expect(above.stops.map((stop) => stop.x)).toEqual([centreX(platformOf("mail"))]);
    expect(below.stops.map((stop) => stop.x)).toEqual([centreX(platformOf("us"))]);
    expect(above.rect.y).toBeGreaterThanOrEqual(0);
    expect(bottom(above.rect)).toBeLessThanOrEqual(platformOf("mail").y);
    expect(below.rect.y).toBeGreaterThanOrEqual(bottom(platformOf("us")));
    for (const rail of layout.rails) {
      expect(rail.rect.x).toBeLessThanOrEqual(0);
      expect(rail.rect.x + rail.rect.w).toBeGreaterThanOrEqual(layout.width);
      expect(solidRects(layout).filter((solid) => overlaps(solid.rect, rail.rect))).toEqual([]);
    }
    // The ore starts under the top track.
    for (const ore of layout.ores) {
      expect(ore.rect.y).toBeGreaterThanOrEqual(bottom(above.rect));
    }
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });

  it("has only a top track when every column flows up", () => {
    const of = factory([line("dev", 2, ends), byTrainUp(line("mail", 1, ends))]);
    const layout = layoutFloor(of, snapshot(of));
    expect(layout.rails.map((rail) => rail.side)).toEqual(["top"]);
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
  });
});
