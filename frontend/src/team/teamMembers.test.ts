import { describe, expect, it } from "vitest";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { madeUpOreWorkItem } from "../stray/fixtures/oreWorkItem";
import { madeUpStrayWorkItem } from "../stray/fixtures/strayWorkItem";
import { teamMembers } from "./teamMembers";

describe("teamMembers", (): void => {
  it("lists everyone assigned or reviewing once, sorted", (): void => {
    expect(teamMembers(sampleFloor as FloorSnapshot)).toEqual(["user-a", "user-b", "user-c", "user-d", "user-e"]);
  });

  it("lists those assigned to work items on no line too", (): void => {
    const floorSnapshot: FloorSnapshot = structuredClone(sampleFloor) as FloorSnapshot;
    const of = (id: number, assignee: string): StrayWorkItem => madeUpStrayWorkItem(id, { assignees: [assignee] });
    floorSnapshot.line_floors[0]!.spilled_work_items = [of(900, "user-spill")];
    floorSnapshot.line_floors[0]!.parked_tank_floors = [{ name: "Stale", label: "x::stale", stray_work_items: [of(901, "user-parked")] }];
    floorSnapshot.ore_patches = [{ name: "support", work_item_count: 1, ore_work_items: [madeUpOreWorkItem(902, { assignees: ["user-ore"] })] }];
    expect(teamMembers(floorSnapshot)).toEqual(["user-a", "user-b", "user-c", "user-d", "user-e", "user-ore", "user-parked", "user-spill"]);
  });

  it("is empty on an empty floor", (): void => {
    expect(teamMembers({ line_floors: [], feature_progresses: [], released_work_item_count: 0, open_work_item_count: 0, parked_work_item_count: 0, off_floor_work_item_count: 0, ore_patches: [] })).toEqual([]);
  });
});
