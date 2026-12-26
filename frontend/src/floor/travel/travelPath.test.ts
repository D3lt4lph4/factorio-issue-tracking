import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFloorConfiguration from "../layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { layoutFloor } from "../layout/floorLayout";
import { contains, type Point } from "../layout/geometry";
import { travelPath } from "./travelPath";

const floorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, sampleFloor as FloorSnapshot);
const station = (label: string) => floorLayout.stations.find((candidate) => candidate.step.label === label)!;
const row = (lineKey: string) => floorLayout.rows.find((candidate) => candidate.lineKey === lineKey)!;

/** Every segment is horizontal or vertical, and every point lies on a belt, a junction, the merger, a station or the target. */
function expectAlongBelts(pathPoints: Point[], targetPoint: Point): void {
  for (let index = 1; index < pathPoints.length - 1; index += 1) {
    const startPoint = pathPoints[index - 1]!;
    const endPoint = pathPoints[index]!;
    expect(startPoint.x === endPoint.x || startPoint.y === endPoint.y, `segment ${index} is straight`).toBe(true);
  }
  const solidRects = [
    ...floorLayout.belts.map((belt) => belt.rect),
    ...floorLayout.junctions.map((junction) => junction.rect),
    ...floorLayout.mergers.map((merger) => merger.rect),
    ...floorLayout.stations.map((each) => each.rect),
    ...floorLayout.storages.map((each) => each.rect),
  ];
  for (const point of pathPoints.slice(0, -1)) {
    expect(solidRects.some((rect) => contains(rect, point, 1e-6)), `${point.x},${point.y} is on the line`).toBe(true);
  }
  expect(pathPoints.at(-1)).toEqual(targetPoint);
}

describe("travelPath", () => {
  it("leaves a storage tank through its outlet into the line's first station", () => {
    const storageLayout = floorLayout.storages.find((each) => each.lineKey === "development")!;
    const doingStationLayout = station("dev::doing");
    const target = { x: doingStationLayout.slots[0]!.x, y: doingStationLayout.slots[0]!.y };
    const pathPoints = travelPath(floorLayout, { kind: "storage", lineKey: "development" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::doing",
      on: "station",
      centrePoint: target,
    })!;
    expect(pathPoints[0]).toEqual({ x: storageLayout.rect.x + storageLayout.rect.w / 2, y: row("development").y });
    expect(pathPoints[1]).toEqual({ x: storageLayout.rect.x + storageLayout.rect.w, y: row("development").y });
    expectAlongBelts(pathPoints, target);
  });


  it("runs forward along a row from a station's output to a spot on a later belt", () => {
    const targetWorkItemLayout = floorLayout.workItems.find((placed) => placed.stepLabel === "dev::review" && placed.on === "belt")!;
    const pathPoints = travelPath(floorLayout, { kind: "station", lineKey: "development", stepLabel: "dev::doing" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::review",
      on: "belt",
      centrePoint: targetWorkItemLayout.centre,
    })!;
    const doingStationLayout = station("dev::doing");
    expect(pathPoints[1]).toEqual({ x: doingStationLayout.rect.x + doingStationLayout.rect.w, y: row("development").y });
    expectAlongBelts(pathPoints, targetWorkItemLayout.centre);
  });

  it("goes from a feeder through its corner, then the merger, into the line it feeds", () => {
    const testStationLayout = station("dev::test");
    const centre = { x: testStationLayout.rect.x + 1, y: testStationLayout.rect.y + 2 };
    const pathPoints = travelPath(floorLayout, { kind: "station", lineKey: "functional", stepLabel: "functional::validation" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::test",
      on: "station",
      centrePoint: centre,
    })!;
    const mergerLayout = floorLayout.mergers[0]!;
    const mergerX = mergerLayout.rect.x + mergerLayout.rect.w / 2;
    expect(pathPoints).toContainEqual({ x: mergerX, y: row("functional").y });
    expect(pathPoints).toContainEqual({ x: mergerX, y: row("development").y });
    expect(pathPoints).toContainEqual({ x: testStationLayout.rect.x, y: row("development").y });
    expectAlongBelts(pathPoints, centre);
  });

  it("brings a new work item from the start of its line", () => {
    const pathPoints = travelPath(floorLayout, { kind: "line_start", lineKey: "bugs" }, { kind: "spot", lineKey: "bugs", stepLabel: "bug::triage", on: "station", centrePoint: station("bug::triage").slots[0]! })!;
    expect(pathPoints[0]).toEqual({ x: row("bugs").startX, y: row("bugs").y });
  });

  it("ends in the silo or an exit chest", () => {
    const siloLayout = floorLayout.silos.find((silo) => silo.lineKey === "development")!;
    const pathPointsToRelease = travelPath(floorLayout, { kind: "station", lineKey: "development", stepLabel: "dev::release" }, { kind: "released", lineKey: "development" })!;
    expect(pathPointsToRelease.at(-1)).toEqual({ x: siloLayout.rect.x + siloLayout.rect.w / 2, y: siloLayout.rect.y + siloLayout.rect.h / 2 });

    const chestLayout = floorLayout.chests.find((chest) => chest.exitLabel === "bug::not-a-bug")!;
    const pathPointsToExit = travelPath(floorLayout, { kind: "station", lineKey: "bugs", stepLabel: "bug::triage" }, { kind: "exit", lineKey: "bugs", exitLabel: "bug::not-a-bug" })!;
    expect(pathPointsToExit.at(-1)).toEqual({ x: chestLayout.rect.x + chestLayout.rect.w / 2, y: chestLayout.rect.y + chestLayout.rect.h / 2 });
    expect(pathPointsToExit.at(-2)).toEqual({ x: chestLayout.rect.x + chestLayout.rect.w / 2, y: row("bugs").y });
  });

  it("finds no way to the exit chest of a column: its work items do not travel", () => {
    const { floorConfiguration, floorSnapshot } = recordedFloors.columnsWithExits;
    const columnsLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const departure = { kind: "station", lineKey: "repairs-down", stepLabel: "repairs-down::0" } as const;
    expect(travelPath(columnsLayout, departure, { kind: "exit", lineKey: "repairs-down", exitLabel: "repairs-down::exit-0" })).toBeNull();
  });

  it("finds no way backwards along a line or into a line not downstream", () => {
    const backPathPoints = travelPath(floorLayout, { kind: "station", lineKey: "development", stepLabel: "dev::test" }, {
      kind: "spot",
      lineKey: "development",
      stepLabel: "dev::doing",
      on: "station",
      centrePoint: station("dev::doing").slots[0]!,
    });
    expect(backPathPoints).toBeNull();
    const sidewaysPathPoints = travelPath(floorLayout, { kind: "station", lineKey: "bugs", stepLabel: "bug::triage" }, {
      kind: "spot",
      lineKey: "technical",
      stepLabel: "technical::draft",
      on: "station",
      centrePoint: station("technical::draft").slots[0]!,
    });
    expect(sidewaysPathPoints).toBeNull();
  });
});
