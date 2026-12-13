import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFactory from "../layout/fixtures/sampleFactory.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { layoutFloor } from "../layout/floorLayout";
import { contains, type Point } from "../layout/geometry";
import { travelPath } from "./travelPath";

const layout = layoutFloor(sampleFactory as Factory, sampleFloor as FloorSnapshot);
const station = (label: string) => layout.stations.find((candidate) => candidate.step.label === label)!;
const row = (lineKey: string) => layout.rows.find((candidate) => candidate.lineKey === lineKey)!;

/** Every segment is horizontal or vertical, and every point lies on a belt, a junction, the merger, a station or the target. */
function expectAlongBelts(path: Point[], target: Point): void {
  for (let index = 1; index < path.length - 1; index += 1) {
    const a = path[index - 1]!;
    const b = path[index]!;
    expect(a.x === b.x || a.y === b.y, `segment ${index} is straight`).toBe(true);
  }
  const solid = [
    ...layout.belts.map((belt) => belt.rect),
    ...layout.junctions.map((junction) => junction.rect),
    ...layout.mergers.map((merger) => merger.rect),
    ...layout.stations.map((each) => each.rect),
    ...layout.storages.map((each) => each.rect),
  ];
  for (const point of path.slice(0, -1)) {
    expect(solid.some((rect) => contains(rect, point, 1e-6)), `${point.x},${point.y} is on the line`).toBe(true);
  }
  expect(path.at(-1)).toEqual(target);
}

describe("travelPath", () => {
  it("leaves a storage tank through its outlet into the line's first station", () => {
    const tank = layout.storages.find((each) => each.lineKey === "development")!;
    const doing = station("dev::doing");
    const target = { x: doing.slots[0]!.x, y: doing.slots[0]!.y };
    const path = travelPath(layout, { kind: "storage", lineKey: "development" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::doing",
      on: "station",
      centre: target,
    })!;
    expect(path[0]).toEqual({ x: tank.rect.x + tank.rect.w / 2, y: row("development").y });
    expect(path[1]).toEqual({ x: tank.rect.x + tank.rect.w, y: row("development").y });
    expectAlongBelts(path, target);
  });


  it("runs forward along a row from a station's output to a spot on a later belt", () => {
    const target = layout.items.find((placed) => placed.stepLabel === "dev::review" && placed.on === "belt")!;
    const path = travelPath(layout, { kind: "station", lineKey: "development", stepLabel: "dev::doing" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::review",
      on: "belt",
      centre: target.centre,
    })!;
    const doing = station("dev::doing");
    expect(path[1]).toEqual({ x: doing.rect.x + doing.rect.w, y: row("development").y });
    expectAlongBelts(path, target.centre);
  });

  it("goes from a feeder through its corner and the merger into the line it feeds", () => {
    const test = station("dev::test");
    const centre = { x: test.rect.x + 1, y: test.rect.y + 2 };
    const path = travelPath(layout, { kind: "station", lineKey: "functional", stepLabel: "functional::validation" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::test",
      on: "station",
      centre,
    })!;
    const merger = layout.mergers[0]!;
    const mergerX = merger.rect.x + merger.rect.w / 2;
    expect(path).toContainEqual({ x: mergerX, y: row("functional").y });
    expect(path).toContainEqual({ x: mergerX, y: row("development").y });
    expect(path).toContainEqual({ x: test.rect.x, y: row("development").y });
    expectAlongBelts(path, centre);
  });

  it("brings a new item from the start of its line", () => {
    const path = travelPath(layout, { kind: "line_start", lineKey: "bugs" }, { kind: "spot", lineKey: "bugs", stepLabel: "bug::triage", on: "station", centre: station("bug::triage").slots[0]! })!;
    expect(path[0]).toEqual({ x: row("bugs").startX, y: row("bugs").y });
  });

  it("ends in the released chest or an exit chest", () => {
    const released = layout.chests.find((chest) => chest.kind === "released")!;
    const toRelease = travelPath(layout, { kind: "station", lineKey: "development", stepLabel: "dev::release" }, { kind: "released", lineKey: "development" })!;
    expect(toRelease.at(-1)).toEqual({ x: released.rect.x + released.rect.w / 2, y: released.rect.y + released.rect.h / 2 });

    const exit = layout.chests.find((chest) => chest.exitLabel === "bug::not-a-bug")!;
    const toExit = travelPath(layout, { kind: "station", lineKey: "bugs", stepLabel: "bug::triage" }, { kind: "exit", lineKey: "bugs", exitLabel: "bug::not-a-bug" })!;
    expect(toExit.at(-1)).toEqual({ x: exit.rect.x + exit.rect.w / 2, y: exit.rect.y + exit.rect.h / 2 });
    expect(toExit.at(-2)).toEqual({ x: exit.rect.x + exit.rect.w / 2, y: row("bugs").y });
  });

  it("finds no way backwards along a line or into a line not downstream", () => {
    const back = travelPath(layout, { kind: "station", lineKey: "development", stepLabel: "dev::test" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::doing",
      on: "station",
      centre: station("dev::doing").slots[0]!,
    });
    expect(back).toBeNull();
    const sideways = travelPath(layout, { kind: "station", lineKey: "bugs", stepLabel: "bug::triage" }, {
      kind: "spot",
      lineKey: "technical",
      stepLabel: "technical::draft",
      on: "station",
      centre: station("technical::draft").slots[0]!,
    });
    expect(sideways).toBeNull();
  });
});
