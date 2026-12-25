import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFloorConfiguration from "../layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { snapshotDiff } from "./snapshotDiff";

const floorConfiguration = sampleFloorConfiguration as FloorConfiguration;
const baseFloorSnapshot = sampleFloor as FloorSnapshot;

function copy(): FloorSnapshot {
  return structuredClone(baseFloorSnapshot);
}

function station(floorSnapshot: FloorSnapshot, label: string) {
  return floorSnapshot.line_floors.flatMap((line) => line.station_floors).find((candidate) => candidate.step_label === label)!;
}

describe("snapshotDiff", () => {
  it("finds nothing between two equal snapshots", () => {
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, copy())).toEqual({ itemMoves: [], vanished: [] });
  });

  it("reports an item now at another station, across lines too", () => {
    const nextFloorSnapshot = copy();
    const floorItem = station(nextFloorSnapshot, "technical::validation").floor_items.pop()!;
    station(nextFloorSnapshot, "dev::doing").floor_items.push(floorItem);
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot).itemMoves).toEqual([
      {
        workItemId: floorItem.work_item_id,
        departure: { kind: "station", lineKey: "technical", stepLabel: "technical::validation" },
        arrival: { kind: "station", lineKey: "development", stepLabel: "dev::doing" },
      },
    ]);
  });

  it("brings a new item in from the start of its line", () => {
    const nextFloorSnapshot = copy();
    const newFloorItem = { ...station(nextFloorSnapshot, "bug::analysis").floor_items[0]!, work_item_id: 1 };
    station(nextFloorSnapshot, "bug::triage").floor_items.push(newFloorItem);
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot).itemMoves).toEqual([
      { workItemId: 1, departure: { kind: "line_start", lineKey: "bugs" }, arrival: { kind: "station", lineKey: "bugs", stepLabel: "bug::triage" } },
    ]);
  });

  describe("an item taken out of a storage while another comes in", () => {
    const nextFloorSnapshot = copy();
    const storageFloor = nextFloorSnapshot.line_floors[3]!.storage_floor!;
    const startedStoredItem = storageFloor.stored_items.shift()!;
    storageFloor.work_item_count -= 1;
    const doingStationFloor = station(nextFloorSnapshot, "dev::doing");
    doingStationFloor.floor_items.push({ ...doingStationFloor.floor_items[0]!, work_item_id: startedStoredItem.work_item_id });
    const returnedFloorItem = station(nextFloorSnapshot, "dev::test").floor_items.pop()!;
    storageFloor.stored_items.push({ ...startedStoredItem, work_item_id: returnedFloorItem.work_item_id });
    const snapshotDiffOfReload = snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot);

    it("brings the first one from its storage", () => {
      expect(snapshotDiffOfReload.itemMoves).toEqual([
        { workItemId: startedStoredItem.work_item_id, departure: { kind: "storage", lineKey: "development" }, arrival: { kind: "station", lineKey: "development", stepLabel: "dev::doing" } },
      ]);
    });

    it("does not move the second one", () => {
      expect(snapshotDiffOfReload.vanished).toEqual([returnedFloorItem.work_item_id]);
    });
  });

  it("sends an item that left to the exit whose count went up", () => {
    const nextFloorSnapshot = copy();
    const floorItem = station(nextFloorSnapshot, "functional::validation").floor_items.pop()!;
    nextFloorSnapshot.line_floors[0]!.exit_counts[0]!.work_item_count += 1;
    expect(snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot).itemMoves).toEqual([
      {
        workItemId: floorItem.work_item_id,
        departure: { kind: "station", lineKey: "functional", stepLabel: "functional::validation" },
        arrival: { kind: "exit", lineKey: "functional", exitLabel: "functional::no-dev" },
      },
    ]);
  });

  it("sends an item that left to the released chest of the line its flow ends in, when that count went up", () => {
    const nextFloorSnapshot = copy();
    const floorItemFromTest = station(nextFloorSnapshot, "dev::test").floor_items.pop()!;
    const floorItemFromDraft = station(nextFloorSnapshot, "technical::draft").floor_items.pop()!;
    nextFloorSnapshot.line_floors[3]!.released_work_item_count += 1;
    nextFloorSnapshot.released_work_item_count += 1;
    const snapshotDiffOfReload = snapshotDiff(floorConfiguration, baseFloorSnapshot, nextFloorSnapshot);
    // The item further down the flow is the one released; the other left without any chest counting it.
    expect(snapshotDiffOfReload.itemMoves).toEqual([
      {
        workItemId: floorItemFromTest.work_item_id,
        departure: { kind: "station", lineKey: "development", stepLabel: "dev::test" },
        arrival: { kind: "released", lineKey: "development" },
      },
    ]);
    expect(snapshotDiffOfReload.vanished).toEqual([floorItemFromDraft.work_item_id]);
  });
});
