import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { MergerLayout, BeltJunctionLayout } from "../layout/feederLayout";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { RecordedFloorName } from "../layout/fixtures/RecordedFloorName";
import sampleFloorConfiguration from "../layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import { type Point, type Rect, contains } from "../layout/geometry";
import type { ChestLayout, RowLayout, SiloLayout, StationLayout, StorageLayout, WorkItemLayout, BeltLayout } from "../layout/line/lineLayout";
import { LinePart } from "../layout/line/LinePart";
import { DepartureKind } from "./DepartureKind";
import type { Departure } from "./snapshotDiff";
import { travelPath } from "./travelPath";
import { TravelTargetKind } from "./TravelTargetKind";

const floorLayout: FloorLayout = layoutFloor(sampleFloorConfiguration as FloorConfiguration, sampleFloor as FloorSnapshot);
const station = (label: string): StationLayout => floorLayout.stations.find((candidate: StationLayout): boolean => candidate.step.label === label)!;
const row = (lineKey: string): RowLayout => floorLayout.rows.find((candidate: RowLayout): boolean => candidate.lineKey === lineKey)!;

/** Every segment is horizontal or vertical, and every point lies on a belt, a junction, the merger, a station or the target. */
function expectAlongBelts(pathPoints: Point[], targetPoint: Point): void {
  for (let index: number = 1; index < pathPoints.length - 1; index += 1) {
    const startPoint: Point = pathPoints[index - 1]!;
    const endPoint: Point = pathPoints[index]!;
    expect(startPoint.x === endPoint.x || startPoint.y === endPoint.y, `segment ${index} is straight`).toBe(true);
  }
  const solidRects: Rect[] = [
    ...floorLayout.belts.map((belt: BeltLayout): Rect => belt.rect),
    ...floorLayout.junctions.map((junction: BeltJunctionLayout): Rect => junction.rect),
    ...floorLayout.mergers.map((merger: MergerLayout): Rect => merger.rect),
    ...floorLayout.stations.map((each: StationLayout): Rect => each.rect),
    ...floorLayout.storages.map((each: StorageLayout): Rect => each.rect),
  ];
  const ROUNDING_ERROR: number = 1e-6;
  for (const point of pathPoints.slice(0, -1)) {
    expect(solidRects.some((rect: Rect): boolean => contains(rect, point, ROUNDING_ERROR)), `${point.x},${point.y} is on the line`).toBe(true);
  }
  expect(pathPoints.at(-1)).toEqual(targetPoint);
}

describe("travelPath", (): void => {
  it("leaves a storage tank through its outlet into the line's first station", (): void => {
    const storageLayout: StorageLayout = floorLayout.storages.find((each: StorageLayout): boolean => each.lineKey === "development")!;
    const doingStationLayout: StationLayout = station("dev::doing");
    const target: Point = { x: doingStationLayout.slots[0]!.x, y: doingStationLayout.slots[0]!.y };
    const pathPoints: Point[] = travelPath(floorLayout, { kind: DepartureKind.Storage, lineKey: "development" }, {
      kind: TravelTargetKind.Spot,
      lineKey: "development",
      stepLabel: "dev::doing",
      on: LinePart.Station,
      centrePoint: target,
    })!;
    expect(pathPoints[0]).toEqual({ x: storageLayout.rect.x + storageLayout.rect.w / 2, y: row("development").y });
    expect(pathPoints[1]).toEqual({ x: storageLayout.rect.x + storageLayout.rect.w, y: row("development").y });
    expectAlongBelts(pathPoints, target);
  });

  it("runs forward along a row from a station's output to a spot on a later belt", (): void => {
    const targetWorkItemLayout: WorkItemLayout = floorLayout.workItems.find((placed: WorkItemLayout): boolean => placed.stepLabel === "dev::review" && placed.on === LinePart.Belt)!;
    const pathPoints: Point[] = travelPath(floorLayout, { kind: DepartureKind.Station, lineKey: "development", stepLabel: "dev::doing" }, {
      kind: TravelTargetKind.Spot,
      lineKey: "development",
      stepLabel: "dev::review",
      on: LinePart.Belt,
      centrePoint: targetWorkItemLayout.centre,
    })!;
    const doingStationLayout: StationLayout = station("dev::doing");
    expect(pathPoints[1]).toEqual({ x: doingStationLayout.rect.x + doingStationLayout.rect.w, y: row("development").y });
    expectAlongBelts(pathPoints, targetWorkItemLayout.centre);
  });

  it("goes from a feeder through its corner, then the merger, into the line it feeds", (): void => {
    const testStationLayout: StationLayout = station("dev::test");
    const centre: Point = { x: testStationLayout.rect.x + 1, y: testStationLayout.rect.y + 2 };
    const pathPoints: Point[] = travelPath(floorLayout, { kind: DepartureKind.Station, lineKey: "functional", stepLabel: "functional::validation" }, {
      kind: TravelTargetKind.Spot,
      lineKey: "development",
      stepLabel: "dev::test",
      on: LinePart.Station,
      centrePoint: centre,
    })!;
    const mergerLayout: MergerLayout = floorLayout.mergers[0]!;
    const mergerX: number = mergerLayout.rect.x + mergerLayout.rect.w / 2;
    expect(pathPoints).toContainEqual({ x: mergerX, y: row("functional").y });
    expect(pathPoints).toContainEqual({ x: mergerX, y: row("development").y });
    expect(pathPoints).toContainEqual({ x: testStationLayout.rect.x, y: row("development").y });
    expectAlongBelts(pathPoints, centre);
  });

  it("brings a new work item from the start of its line", (): void => {
    const pathPoints: Point[] = travelPath(floorLayout, { kind: DepartureKind.LineStart, lineKey: "bugs" }, { kind: TravelTargetKind.Spot, lineKey: "bugs", stepLabel: "bug::triage", on: LinePart.Station, centrePoint: station("bug::triage").slots[0]! })!;
    expect(pathPoints[0]).toEqual({ x: row("bugs").startX, y: row("bugs").y });
  });

  it("ends in the middle of the silo for a released work item", (): void => {
    const siloLayout: SiloLayout = floorLayout.silos.find((silo: SiloLayout): boolean => silo.lineKey === "development")!;
    const pathPointsToRelease: Point[] = travelPath(floorLayout, { kind: DepartureKind.Station, lineKey: "development", stepLabel: "dev::release" }, { kind: TravelTargetKind.Released, lineKey: "development" })!;
    expect(pathPointsToRelease.at(-1)).toEqual({ x: siloLayout.rect.x + siloLayout.rect.w / 2, y: siloLayout.rect.y + siloLayout.rect.h / 2 });
  });

  it("turns off the row into the exit chest of a work item that left by it", (): void => {
    const chestLayout: ChestLayout = floorLayout.chests.find((chest: ChestLayout): boolean => chest.exitLabel === "bug::not-a-bug")!;
    const pathPointsToExit: Point[] = travelPath(floorLayout, { kind: DepartureKind.Station, lineKey: "bugs", stepLabel: "bug::triage" }, { kind: TravelTargetKind.Exit, lineKey: "bugs", exitLabel: "bug::not-a-bug" })!;
    expect(pathPointsToExit.at(-1)).toEqual({ x: chestLayout.rect.x + chestLayout.rect.w / 2, y: chestLayout.rect.y + chestLayout.rect.h / 2 });
    expect(pathPointsToExit.at(-2)).toEqual({ x: chestLayout.rect.x + chestLayout.rect.w / 2, y: row("bugs").y });
  });

  it("finds no way to the exit chest of a column: its work items do not travel", (): void => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.ColumnsWithExits];
    const columnsLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    const departure: Departure = { kind: DepartureKind.Station, lineKey: "repairs-down", stepLabel: "repairs-down::0" };
    expect(travelPath(columnsLayout, departure, { kind: TravelTargetKind.Exit, lineKey: "repairs-down", exitLabel: "repairs-down::exit-0" })).toBeNull();
  });

  it("finds no way backwards along a line", (): void => {
    const backPathPoints: Point[] | null = travelPath(floorLayout, { kind: DepartureKind.Station, lineKey: "development", stepLabel: "dev::test" }, {
      kind: TravelTargetKind.Spot,
      lineKey: "development",
      stepLabel: "dev::doing",
      on: LinePart.Station,
      centrePoint: station("dev::doing").slots[0]!,
    });
    expect(backPathPoints).toBeNull();
  });

  it("finds no way into a line that is not downstream", (): void => {
    const sidewaysPathPoints: Point[] | null = travelPath(floorLayout, { kind: DepartureKind.Station, lineKey: "bugs", stepLabel: "bug::triage" }, {
      kind: TravelTargetKind.Spot,
      lineKey: "technical",
      stepLabel: "technical::draft",
      on: LinePart.Station,
      centrePoint: station("technical::draft").slots[0]!,
    });
    expect(sidewaysPathPoints).toBeNull();
  });
});
