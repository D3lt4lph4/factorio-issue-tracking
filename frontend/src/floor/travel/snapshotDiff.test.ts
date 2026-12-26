import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { FloorWorkItem } from "../../api/generated/FloorWorkItem";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { StorageFloor } from "../../api/generated/StorageFloor";
import type { StoredWorkItem } from "../../api/generated/StoredWorkItem";
import sampleFloorConfiguration from "../layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { ArrivalKind } from "./ArrivalKind";
import { DepartureKind } from "./DepartureKind";
import { type SnapshotDiff, snapshotDiff } from "./snapshotDiff";
import type { LineFloor } from "../../api/generated/LineFloor";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;
const baseFloorSnapshot: FloorSnapshot = sampleFloor as FloorSnapshot;

function copy(): FloorSnapshot {
  return structuredClone(baseFloorSnapshot);
}

function station(floorSnapshot: FloorSnapshot, label: string): StationFloor {
  return floorSnapshot.line_floors.flatMap((line: LineFloor): StationFloor[] => line.station_floors).find((candidate: StationFloor): boolean => candidate.step_label === label)!;
}

const DEVELOPMENT_LINE_INDEX: number = 3;
const FUNCTIONAL_LINE_INDEX: number = 0;
const NEW_WORK_ITEM_ID: number = 1;

describe("snapshotDiff", (): void => {
  it("finds nothing between two equal snapshots", (): void => {
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, copy())).toEqual({ workItemMoves: [], vanishedWorkItemIds: [] });
  });

  it("reports a work item now at another station, across lines too", (): void => {
    const nextFloorSnapshot: FloorSnapshot = copy();
    const floorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "technical::validation").floor_work_items.pop()!;
    station(nextFloorSnapshot, "dev::doing").floor_work_items.push(floorWorkItem);
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot).workItemMoves).toEqual([
      {
        workItemId: floorWorkItem.work_item_id,
        departure: { kind: DepartureKind.Station, lineKey: "technical", stepLabel: "technical::validation" },
        arrival: { kind: ArrivalKind.Station, lineKey: "development", stepLabel: "dev::doing" },
      },
    ]);
  });

  it("brings a new work item in from the start of its line", (): void => {
    const nextFloorSnapshot: FloorSnapshot = copy();
    const newFloorWorkItem: FloorWorkItem = { ...station(nextFloorSnapshot, "bug::analysis").floor_work_items[0]!, work_item_id: NEW_WORK_ITEM_ID };
    station(nextFloorSnapshot, "bug::triage").floor_work_items.push(newFloorWorkItem);
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot).workItemMoves).toEqual([
      { workItemId: NEW_WORK_ITEM_ID, departure: { kind: DepartureKind.LineStart, lineKey: "bugs" }, arrival: { kind: ArrivalKind.Station, lineKey: "bugs", stepLabel: "bug::triage" } },
    ]);
  });

  describe("a work item taken out of a storage while another comes in", (): void => {
    const nextFloorSnapshot: FloorSnapshot = copy();
    const storageFloor: StorageFloor = nextFloorSnapshot.line_floors[DEVELOPMENT_LINE_INDEX]!.storage_floor!;
    const startedStoredWorkItem: StoredWorkItem = storageFloor.stored_work_items.shift()!;
    storageFloor.work_item_count -= 1;
    const doingStationFloor: StationFloor = station(nextFloorSnapshot, "dev::doing");
    doingStationFloor.floor_work_items.push({ ...doingStationFloor.floor_work_items[0]!, work_item_id: startedStoredWorkItem.work_item_id });
    const returnedFloorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "dev::test").floor_work_items.pop()!;
    storageFloor.stored_work_items.push({ ...startedStoredWorkItem, work_item_id: returnedFloorWorkItem.work_item_id });
    const snapshotDiffOfReload: SnapshotDiff = snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot);

    it("brings the first one from its storage", (): void => {
      expect(snapshotDiffOfReload.workItemMoves).toEqual([
        { workItemId: startedStoredWorkItem.work_item_id, departure: { kind: DepartureKind.Storage, lineKey: "development" }, arrival: { kind: ArrivalKind.Station, lineKey: "development", stepLabel: "dev::doing" } },
      ]);
    });

    it("does not move the one put back in the storage, which vanishes from its station", (): void => {
      expect(snapshotDiffOfReload.vanishedWorkItemIds).toEqual([returnedFloorWorkItem.work_item_id]);
    });
  });

  it("sends a work item that left to the exit whose count went up", (): void => {
    const nextFloorSnapshot: FloorSnapshot = copy();
    const floorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "functional::validation").floor_work_items.pop()!;
    nextFloorSnapshot.line_floors[FUNCTIONAL_LINE_INDEX]!.exit_counts[0]!.work_item_count += 1;
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot).workItemMoves).toEqual([
      {
        workItemId: floorWorkItem.work_item_id,
        departure: { kind: DepartureKind.Station, lineKey: "functional", stepLabel: "functional::validation" },
        arrival: { kind: ArrivalKind.Exit, lineKey: "functional", exitLabel: "functional::no-dev" },
      },
    ]);
  });

  describe("two work items left, and the released count of the line their flow ends in went up by one", (): void => {
    const nextFloorSnapshot: FloorSnapshot = copy();
    const floorWorkItemFromTest: FloorWorkItem = station(nextFloorSnapshot, "dev::test").floor_work_items.pop()!;
    const floorWorkItemFromDraft: FloorWorkItem = station(nextFloorSnapshot, "technical::draft").floor_work_items.pop()!;
    nextFloorSnapshot.line_floors[DEVELOPMENT_LINE_INDEX]!.released_work_item_count += 1;
    nextFloorSnapshot.released_work_item_count += 1;
    const snapshotDiffOfReload: SnapshotDiff = snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot);

    it("sends the one further down the flow to the released chest", (): void => {
      expect(snapshotDiffOfReload.workItemMoves).toEqual([
        {
          workItemId: floorWorkItemFromTest.work_item_id,
          departure: { kind: DepartureKind.Station, lineKey: "development", stepLabel: "dev::test" },
          arrival: { kind: ArrivalKind.Released, lineKey: "development" },
        },
      ]);
    });

    it("lets the other one vanish, as no chest counts it", (): void => {
      expect(snapshotDiffOfReload.vanishedWorkItemIds).toEqual([floorWorkItemFromDraft.work_item_id]);
    });
  });
});
