import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorItem } from "../../api/generated/FloorItem";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { Line } from "../../api/generated/Line";
import type { StationFloor } from "../../api/generated/StationFloor";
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
    destination,
  };
}

const feeds = (target: string): Line["destination"] => ({ kind: "feeds", line: target });
const ends: Line["destination"] = { kind: "ends_at", state: "released" };

function factory(lines: Line[]): Factory {
  return { gitlab: { groups: [], projects: [] }, feature_source: { kind: "epic" }, lines, checks: [] };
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
    days_in_step: 1,
    expected_days: 2,
    tone: "within",
    schedule: "none",
    warnings: [],
    place,
    merge_requests: [],
  };
}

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
    })),
    features: [],
    released: 7,
    off_floor: 0,
  };
}

function solidRects(layout: FloorLayout): { name: string; rect: Rect }[] {
  return [
    ...layout.stations.map((station) => ({ name: `station ${station.step.label}`, rect: station.rect })),
    ...layout.belts.map((belt, index) => ({ name: `belt ${index} of ${belt.lineKey}`, rect: belt.rect })),
    ...layout.mergers.map((merger) => ({ name: `merger into ${merger.intoLineKey}`, rect: merger.rect })),
    ...layout.chests.map((chest) => ({ name: `chest ${chest.label} of ${chest.lineKey}`, rect: chest.rect })),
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
  it("lays a single line left to right: belt, station, belt, station, then the released chest", () => {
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
    const released = layout.chests.find((chest) => chest.kind === "released")!;
    expect(released.count).toBe(7);
    expect(released.label).toBe("released");
    expect(released.rect.x).toBeGreaterThan(stations[2]!.rect.x);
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

    expect(layout.chests.filter((chest) => chest.kind === "exit")).toHaveLength(3);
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
    expectNothingOverlaps(layout);
    expectEverythingInside(layout);
    expectItemsInPlace(layout);
  });

  it("gives each line that ends its own released chest with its own count", () => {
    const two = factory([line("a", 1, ends), line("b", 1, ends)]);
    const floor = snapshot(two, () => 1);
    floor.lines[0]!.released = 2;
    floor.lines[1]!.released = 5;
    const layout = layoutFloor(two, floor);
    const counts = layout.chests.filter((chest) => chest.kind === "released").map((chest) => [chest.lineKey, chest.count]);
    expect(counts).toEqual([
      ["a", 2],
      ["b", 5],
    ]);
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
});
