import { describe, expect, it } from "vitest";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { teamMembers } from "./teamMembers";

describe("teamMembers", () => {
  it("lists everyone assigned or reviewing once, sorted", () => {
    expect(teamMembers(sampleFloor as FloorSnapshot)).toEqual(["user-a", "user-b", "user-c", "user-d", "user-e"]);
  });

  it("lists those assigned to work items on no line too", () => {
    const floorSnapshot: FloorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
    const of = (id: number, assignee: string): StrayWorkItem => ({
      work_item_id: id, iid: id, project_path: "group/project", title: "Item", web_url: "https://gitlab.example/item",
      assignees: [assignee], feature_ids: [], client_key: null, labels: [], updated_at: "2026-11-03T09:00:00Z",
    });
    floorSnapshot.line_floors[0]!.spilled_work_items = [of(900, "user-spill")];
    floorSnapshot.line_floors[0]!.parked_tank_floors = [{ name: "Stale", label: "x::stale", stray_work_items: [of(901, "user-parked")] }];
    floorSnapshot.ore_patches = [{ name: "support", work_item_count: 1, stray_work_items: [of(902, "user-ore")] }];
    expect(teamMembers(floorSnapshot)).toEqual(["user-a", "user-b", "user-c", "user-d", "user-e", "user-ore", "user-parked", "user-spill"]);
  });

  it("is empty on an empty floor", () => {
    expect(teamMembers({ line_floors: [], feature_progresses: [], released_work_item_count: 0, open_work_item_count: 0, parked_work_item_count: 0, off_floor_work_item_count: 0, ore_patches: [] })).toEqual([]);
  });
});
