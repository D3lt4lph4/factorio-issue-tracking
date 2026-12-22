import { describe, expect, it } from "vitest";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { teamMembers } from "./teamMembers";

describe("teamMembers", () => {
  it("lists every assignee and reviewer once, sorted", () => {
    expect(teamMembers(sampleFloor as FloorSnapshot)).toEqual(["user-a", "user-b", "user-c", "user-d", "user-e"]);
  });

  it("lists the assignees of the parked, spilled and ore work items too", () => {
    const floor = structuredClone(sampleFloor) as FloorSnapshot;
    const of = (id: number, assignee: string) => ({
      work_item_id: id, iid: id, project_path: "group/project", title: "Item", web_url: "https://gitlab.example/item",
      assignees: [assignee], features: [], client: null, labels: [], updated_at: "2026-11-03T09:00:00Z",
    });
    floor.lines[0]!.spilled = [of(900, "user-spill")];
    floor.lines[0]!.parked = [{ name: "Stale", label: "x::stale", items: [of(901, "user-parked")] }];
    floor.ore = [{ name: "support", count: 1, items: [of(902, "user-ore")] }];
    expect(teamMembers(floor)).toEqual(["user-a", "user-b", "user-c", "user-d", "user-e", "user-ore", "user-parked", "user-spill"]);
  });

  it("is empty on an empty floor", () => {
    expect(teamMembers({ lines: [], features: [], released: 0, open: 0, parked: 0, off_floor: 0, ore: [] })).toEqual([]);
  });
});
