import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFactory from "../layout/fixtures/sampleFactory.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { snapshotDiff } from "./snapshotDiff";

const factory = sampleFactory as Factory;
const base = sampleFloor as FloorSnapshot;

function copy(): FloorSnapshot {
  return structuredClone(base);
}

function station(snapshot: FloorSnapshot, label: string) {
  return snapshot.line_floors.flatMap((line) => line.station_floors).find((candidate) => candidate.step_label === label)!;
}

describe("snapshotDiff", () => {
  it("finds nothing between two equal snapshots", () => {
    expect(snapshotDiff(factory, base, copy())).toEqual({ moves: [], vanished: [] });
  });

  it("reports an item now at another station, across lines too", () => {
    const next = copy();
    const item = station(next, "technical::validation").floor_items.pop()!;
    station(next, "dev::doing").floor_items.push(item);
    expect(snapshotDiff(factory, base, next).moves).toEqual([
      {
        workItemId: item.work_item_id,
        from: { kind: "station", lineKey: "technical", stepLabel: "technical::validation" },
        to: { kind: "station", lineKey: "development", stepLabel: "dev::doing" },
      },
    ]);
  });

  it("brings a new item in from the start of its line", () => {
    const next = copy();
    const item = { ...station(next, "bug::analysis").floor_items[0]!, work_item_id: 1 };
    station(next, "bug::triage").floor_items.push(item);
    expect(snapshotDiff(factory, base, next).moves).toEqual([
      { workItemId: 1, from: { kind: "line_start", lineKey: "bugs" }, to: { kind: "station", lineKey: "bugs", stepLabel: "bug::triage" } },
    ]);
  });

  it("brings an item taken out of a storage from that storage, and lets items come into a storage without a move", () => {
    const next = copy();
    const storage = next.line_floors[3]!.storage_floor!;
    const started = storage.stored_items.shift()!;
    storage.work_item_count -= 1;
    const doing = station(next, "dev::doing");
    doing.floor_items.push({ ...doing.floor_items[0]!, work_item_id: started.work_item_id });
    const back = station(next, "dev::test").floor_items.pop()!;
    storage.stored_items.push({ ...started, work_item_id: back.work_item_id });
    const diff = snapshotDiff(factory, base, next);
    expect(diff.moves).toEqual([
      { workItemId: started.work_item_id, from: { kind: "storage", lineKey: "development" }, to: { kind: "station", lineKey: "development", stepLabel: "dev::doing" } },
    ]);
    expect(diff.vanished).toEqual([back.work_item_id]);
  });

  it("sends an item that left to the exit whose count went up", () => {
    const next = copy();
    const item = station(next, "functional::validation").floor_items.pop()!;
    next.line_floors[0]!.exit_counts[0]!.work_item_count += 1;
    expect(snapshotDiff(factory, base, next).moves).toEqual([
      {
        workItemId: item.work_item_id,
        from: { kind: "station", lineKey: "functional", stepLabel: "functional::validation" },
        to: { kind: "exit", lineKey: "functional", exitLabel: "functional::no-dev" },
      },
    ]);
  });

  it("sends an item that left to the released chest of the line its flow ends in, when that count went up", () => {
    const next = copy();
    const fromTest = station(next, "dev::test").floor_items.pop()!;
    const fromDraft = station(next, "technical::draft").floor_items.pop()!;
    next.line_floors[3]!.released_work_item_count += 1;
    next.released_work_item_count += 1;
    const diff = snapshotDiff(factory, base, next);
    // The item further down the flow is the one released; the other left without any chest counting it.
    expect(diff.moves).toEqual([
      {
        workItemId: fromTest.work_item_id,
        from: { kind: "station", lineKey: "development", stepLabel: "dev::test" },
        to: { kind: "released", lineKey: "development" },
      },
    ]);
    expect(diff.vanished).toEqual([fromDraft.work_item_id]);
  });
});
