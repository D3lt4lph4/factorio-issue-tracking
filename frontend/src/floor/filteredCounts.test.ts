import { describe, expect, it } from "vitest";
import type { FloorItem } from "../api/generated/FloorItem";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { LineFloor } from "../api/generated/LineFloor";
import type { Silo } from "../api/generated/Silo";
import type { StoredItem } from "../api/generated/StoredItem";
import type { StrayItem } from "../api/generated/StrayItem";
import { filterName, loadedCount, matchedCount, openCounts } from "./filteredCounts";

const none = { featureId: null, teamMember: null };
const ofAlice = { featureId: null, teamMember: "alice" };
const ofBilling = { featureId: 7, teamMember: null };

function atStation(id: number, assignees: string[], features: number[] = [], reviewers: string[] = []): FloorItem {
  return {
    work_item_id: id,
    iid: id,
    project_path: "group/project",
    title: `Item ${id}`,
    web_url: "https://gitlab.example/item",
    assignees,
    features,
    days_in_step: 1,
    expected_days: 2,
    tone: "within",
    schedule: "none",
    warnings: [],
    place: "in_work",
    merge_requests: reviewers.length > 0 ? [{ repository: "api", web_url: "https://gitlab.example/mr", reviewers }] : [],
  };
}

function stray(id: number, assignees: string[], features: number[] = []): StrayItem {
  return {
    work_item_id: id,
    iid: id,
    project_path: "group/project",
    title: `Item ${id}`,
    web_url: "https://gitlab.example/item",
    assignees,
    features,
    labels: [],
    updated_at: "2026-11-03T09:00:00Z",
  };
}

const silo: Silo = {
  loading: { title: "Sprint 12", start_date: "2026-12-07", due_date: "2026-12-18", count: 3 },
  loading_items: ["alice", "bruno", "alice"].map((assignee, index) => ({
    work_item_id: 50 + index,
    iid: 50 + index,
    project_path: "group/project",
    title: "Closed",
    web_url: "https://gitlab.example/closed",
    assignees: [assignee],
    closed_at: "2026-12-10T09:00:00Z",
  })),
  launched: [],
  total: 3,
};

/** One line: a station with three items, a storage with two, a parked tank with two, two spilled items; and an ore patch of two. */
function floor(): FloorSnapshot {
  const line: LineFloor = {
    key: "dev",
    stations: [
      {
        step_label: "dev::doing",
        state: "running",
        belt: "moving",
        items: [atStation(1, ["alice"], [7]), atStation(2, ["bruno"], [7], ["alice"]), atStation(3, ["bruno"])],
        lacking_requirement: 0,
      },
    ],
    exits: [],
    released: 0,
    silo,
    spilled: [stray(20, ["alice"]), stray(21, [])],
    parked: [{ name: "Stale", label: "dev::stale", items: [stray(30, ["alice"], [7]), stray(31, ["bruno"])] }],
    storage: {
      name: "Backlog",
      label: "dev::backlog",
      capacity: null,
      count: 2,
      overflowing: false,
      items: [{ ...stray(10, ["alice"]), priority: null, warnings: [] }, { ...stray(11, ["bruno"], [7]), priority: null, warnings: [] }] as unknown as StoredItem[],
    },
  };
  return {
    lines: [line],
    features: [{ feature_id: 7, title: "Billing", web_url: null, released: 0, open: 4, not_started: 2, stuck: null }],
    released: 0,
    open: 11,
    parked: 2,
    off_floor: 4,
    ore: [{ name: "support", count: 2, items: [stray(40, ["alice"]), stray(41, ["bruno"], [7])] }],
  };
}

describe("matchedCount", () => {
  it("is null without a filter: the place shows its own total", () => {
    expect(matchedCount(floor().lines[0]!.stations[0]!.items, none)).toBeNull();
  });

  it("counts the items of a station assigned to the team member or reviewed by them", () => {
    expect(matchedCount(floor().lines[0]!.stations[0]!.items, ofAlice)).toBe(2);
  });

  it("counts the matching items of a storage, a parked tank, spilled items and an ore patch", () => {
    const line = floor().lines[0]!;
    expect(matchedCount(line.storage!.items, ofAlice)).toBe(1);
    expect(matchedCount(line.parked[0]!.items, ofAlice)).toBe(1);
    expect(matchedCount(line.spilled, ofAlice)).toBe(1);
    expect(matchedCount(floor().ore[0]!.items, ofAlice)).toBe(1);
  });

  it("counts on the feature as well, and on both when both are set", () => {
    const line = floor().lines[0]!;
    expect(matchedCount(line.stations[0]!.items, ofBilling)).toBe(2);
    expect(matchedCount(line.parked[0]!.items, ofBilling)).toBe(1);
    expect(matchedCount(floor().ore[0]!.items, ofBilling)).toBe(1);
    expect(matchedCount(line.stations[0]!.items, { featureId: 7, teamMember: "bruno" })).toBe(1);
    expect(matchedCount(floor().ore[0]!.items, { featureId: 7, teamMember: "alice" })).toBe(0);
  });
});

describe("loadedCount", () => {
  it("counts the work items of the rocket being loaded that are assigned to the team member", () => {
    expect(loadedCount(silo, ofAlice)).toBe(2);
    expect(loadedCount(silo, { featureId: null, teamMember: "chloe" })).toBe(0);
  });

  it("is null without a team member, and when no rocket is being loaded", () => {
    expect(loadedCount(silo, none)).toBeNull();
    expect(loadedCount(silo, ofBilling)).toBeNull();
    expect(loadedCount({ ...silo, loading: null, loading_items: [] }, ofAlice)).toBeNull();
  });
});

describe("openCounts", () => {
  it("gives the counts of the snapshot without a filter", () => {
    expect(openCounts(floor(), none)).toEqual({ open: 11, parked: 2, off_floor: 4 });
  });

  it("counts the matching open work items with one: at the stations and in the storages, parked, spilled and ore", () => {
    // Alice: 2 at the station, 1 stored, 1 parked, 1 spilled, 1 ore.
    expect(openCounts(floor(), ofAlice)).toEqual({ open: 6, parked: 1, off_floor: 2 });
    // Billing: 2 at the station, 1 stored, 1 parked, 1 ore.
    expect(openCounts(floor(), ofBilling)).toEqual({ open: 5, parked: 1, off_floor: 1 });
  });
});

describe("filterName", () => {
  it("is the team member, the title of the feature, or both", () => {
    expect(filterName(floor(), ofAlice)).toBe("alice");
    expect(filterName(floor(), ofBilling)).toBe("Billing");
    expect(filterName(floor(), { featureId: 7, teamMember: "alice" })).toBe("Billing, alice");
  });

  it("is null without a filter", () => {
    expect(filterName(floor(), none)).toBeNull();
  });
});
