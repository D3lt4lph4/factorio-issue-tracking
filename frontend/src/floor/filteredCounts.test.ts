import { describe, expect, it } from "vitest";
import type { FloorItem } from "../api/generated/FloorItem";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { LineFloor } from "../api/generated/LineFloor";
import type { Silo } from "../api/generated/Silo";
import type { StoredItem } from "../api/generated/StoredItem";
import type { StrayItem } from "../api/generated/StrayItem";
import { filterName, loadedCount, matchedCount, openCounts } from "./filteredCounts";

const none = { featureId: null, teamMember: null, clientChoice: null };
const ofAlice = { featureId: null, teamMember: "alice", clientChoice: null };
const ofBilling = { featureId: 7, teamMember: null, clientChoice: null };

function floorItem(id: number, { assignees, featureIds = [], reviewers = [] }: { assignees: string[]; featureIds?: number[]; reviewers?: string[] }): FloorItem {
  return {
    work_item_id: id,
    iid: id,
    project_path: "group/project",
    title: `Item ${id}`,
    web_url: "https://gitlab.example/item",
    assignees,
    feature_ids: featureIds,
    client_key: null,
    days_in_step: 1,
    expected_days: 2,
    age_tone: "within",
    work_item_deadline_status: "none",
    item_warnings: [],
    item_place: "in_work",
    item_merge_requests: reviewers.length > 0 ? [{ repository: "api", web_url: "https://gitlab.example/mr", reviewers }] : [],
  };
}

function strayItem(id: number, { assignees, featureIds = [] }: { assignees: string[]; featureIds?: number[] }): StrayItem {
  return {
    work_item_id: id,
    iid: id,
    project_path: "group/project",
    title: `Item ${id}`,
    web_url: "https://gitlab.example/item",
    assignees,
    feature_ids: featureIds,
    client_key: null,
    labels: [],
    updated_at: "2026-11-03T09:00:00Z",
  };
}

const clients = [
  { key: "haropa", name: "Haropa", label: "Haropa", projects: [] },
  { key: "rouen", name: "Rouen", label: "Rouen", projects: [] },
];
const withoutFeature = { featureId: "none" as const, teamMember: null, clientChoice: null };
const ofAnyClient = { featureId: null, teamMember: null, clientChoice: { kind: "any" as const } };
const ofHaropa = { featureId: null, teamMember: null, clientChoice: { kind: "one" as const, key: "haropa" } };

/** The floor where item 1 (at the station) and item 20 (spilled) are of Haropa, and item 10 (stored) of Rouen. */
function floorWithClients(): FloorSnapshot {
  const floorSnapshot = floor();
  const lineFloor = floorSnapshot.line_floors[0]!;
  lineFloor.station_floors[0]!.floor_items[0]!.client_key = "haropa";
  lineFloor.spilled_items[0]!.client_key = "haropa";
  lineFloor.storage_floor!.stored_items[0]!.client_key = "rouen";
  return floorSnapshot;
}

const silo: Silo = {
  loading_rocket: { title: "Sprint 12", start_date: "2026-12-07", due_date: "2026-12-18", work_item_count: 3 },
  loading_rocket_items: ["alice", "bruno", "alice"].map((assignee, index) => ({
    work_item_id: 50 + index,
    iid: 50 + index,
    project_path: "group/project",
    title: "Closed",
    web_url: "https://gitlab.example/closed",
    assignees: [assignee],
    closed_at: "2026-12-10T09:00:00Z",
  })),
  launched_rockets: [],
  closed_work_item_count: 3,
};

/** One line: a station with three items, a storage with two, a parked tank with two, two spilled items; and an ore patch of two. */
function floor(): FloorSnapshot {
  const lineFloor: LineFloor = {
    key: "dev",
    station_floors: [
      {
        step_label: "dev::doing",
        station_state: "running",
        belt_state: "moving",
        floor_items: [floorItem(1, { assignees: ["alice"], featureIds: [7] }), floorItem(2, { assignees: ["bruno"], featureIds: [7], reviewers: ["alice"] }), floorItem(3, { assignees: ["bruno"] })],
        work_item_count_lacking_requirement: 0,
      },
    ],
    exit_counts: [],
    released_work_item_count: 0,
    silo,
    spilled_items: [strayItem(20, { assignees: ["alice"] }), strayItem(21, { assignees: [] })],
    parked_tank_floors: [{ name: "Stale", label: "dev::stale", stray_items: [strayItem(30, { assignees: ["alice"], featureIds: [7] }), strayItem(31, { assignees: ["bruno"] })] }],
    storage_floor: {
      name: "Backlog",
      label: "dev::backlog",
      capacity: null,
      work_item_count: 2,
      overflowing: false,
      stored_items: [{ ...strayItem(10, { assignees: ["alice"] }), priority: null, item_warnings: [] }, { ...strayItem(11, { assignees: ["bruno"], featureIds: [7] }), priority: null, item_warnings: [] }] as unknown as StoredItem[],
    },
  };
  return {
    line_floors: [lineFloor],
    feature_progresses: [{ feature_id: 7, title: "Billing", web_url: null, released_work_item_count: 0, open_work_item_count: 4, not_started_work_item_count: 2, stuck_at: null }],
    released_work_item_count: 0,
    open_work_item_count: 11,
    parked_work_item_count: 2,
    off_floor_work_item_count: 4,
    ore_patches: [{ name: "support", work_item_count: 2, stray_items: [strayItem(40, { assignees: ["alice"] }), strayItem(41, { assignees: ["bruno"], featureIds: [7] })] }],
  };
}

describe("matchedCount", () => {
  it("is null without a filter: the place shows its own total", () => {
    expect(matchedCount(floor().line_floors[0]!.station_floors[0]!.floor_items, none)).toBeNull();
  });

  it("counts the items of a station assigned to the team member or reviewed by them", () => {
    expect(matchedCount(floor().line_floors[0]!.station_floors[0]!.floor_items, ofAlice)).toBe(2);
  });

  describe("the places other than stations", () => {
    const lineFloor = floor().line_floors[0]!;

    it("count the matching items of a storage", () => {
      expect(matchedCount(lineFloor.storage_floor!.stored_items, ofAlice)).toBe(1);
    });

    it("count the matching items of a parked tank", () => {
      expect(matchedCount(lineFloor.parked_tank_floors[0]!.stray_items, ofAlice)).toBe(1);
    });

    it("count the matching spilled items", () => {
      expect(matchedCount(lineFloor.spilled_items, ofAlice)).toBe(1);
    });

    it("count the matching items of an ore patch", () => {
      expect(matchedCount(floor().ore_patches[0]!.stray_items, ofAlice)).toBe(1);
    });
  });

  describe("the feature filter", () => {
    const lineFloor = floor().line_floors[0]!;

    it("counts the items of the feature", () => {
      expect(matchedCount(lineFloor.station_floors[0]!.floor_items, ofBilling)).toBe(2);
      expect(matchedCount(lineFloor.parked_tank_floors[0]!.stray_items, ofBilling)).toBe(1);
      expect(matchedCount(floor().ore_patches[0]!.stray_items, ofBilling)).toBe(1);
    });

    it("counts only what the team member filter matches too", () => {
      expect(matchedCount(lineFloor.station_floors[0]!.floor_items, { featureId: 7, teamMember: "bruno", clientChoice: null })).toBe(1);
      expect(matchedCount(floor().ore_patches[0]!.stray_items, { featureId: 7, teamMember: "alice", clientChoice: null })).toBe(0);
    });
  });
});

describe("loadedCount", () => {
  it("counts the work items of the rocket being loaded that are assigned to the team member", () => {
    expect(loadedCount(silo, ofAlice)).toBe(2);
    expect(loadedCount(silo, { featureId: null, teamMember: "chloe", clientChoice: null })).toBe(0);
  });

  describe("has no count of its own to show", () => {
    it("is null without a team member", () => {
      expect(loadedCount(silo, none)).toBeNull();
      expect(loadedCount(silo, ofBilling)).toBeNull();
    });

    it("is null when no rocket is being loaded", () => {
      expect(loadedCount({ ...silo, loading_rocket: null, loading_rocket_items: [] }, ofAlice)).toBeNull();
    });
  });
});

describe("openCounts", () => {
  it("gives the counts of the snapshot without a filter", () => {
    expect(openCounts(floor(), none)).toEqual({ open_work_item_count: 11, parked_work_item_count: 2, off_floor_work_item_count: 4 });
  });

  it("counts the matching open work items wherever they are with a filter", () => {
    // Alice: 2 at the station, 1 stored, 1 parked, 1 spilled, 1 ore.
    expect(openCounts(floor(), ofAlice)).toEqual({ open_work_item_count: 6, parked_work_item_count: 1, off_floor_work_item_count: 2 });
    // Billing: 2 at the station, 1 stored, 1 parked, 1 ore.
    expect(openCounts(floor(), ofBilling)).toEqual({ open_work_item_count: 5, parked_work_item_count: 1, off_floor_work_item_count: 1 });
  });
});

describe("openCounts with the no-feature and client filters", () => {
  it("counts the open work items belonging to no feature", () => {
    // Without a feature: 1 at the station, 1 stored, 1 parked, 2 spilled, 1 ore.
    expect(openCounts(floor(), withoutFeature)).toEqual({ open_work_item_count: 6, parked_work_item_count: 1, off_floor_work_item_count: 3 });
  });

  it("counts the open work items of any client, or of one client", () => {
    expect(openCounts(floorWithClients(), ofAnyClient)).toEqual({ open_work_item_count: 3, parked_work_item_count: 0, off_floor_work_item_count: 1 });
    expect(openCounts(floorWithClients(), ofHaropa)).toEqual({ open_work_item_count: 2, parked_work_item_count: 0, off_floor_work_item_count: 1 });
    expect(matchedCount(floorWithClients().line_floors[0]!.storage_floor!.stored_items, ofHaropa)).toBe(0);
  });
});

describe("filterName with the no-feature and client filters", () => {
  describe("names each kind of filter", () => {
    it("names the no-feature filter", () => {
      expect(filterName(floor(), clients, withoutFeature)).toBe("No epic");
    });

    it("names the filter on any client", () => {
      expect(filterName(floor(), clients, ofAnyClient)).toBe("Any client");
    });

    it("names a client by its name", () => {
      expect(filterName(floor(), clients, ofHaropa)).toBe("Haropa");
    });

    it("joins the client to the team member", () => {
      expect(filterName(floor(), clients, { ...ofHaropa, teamMember: "alice" })).toBe("Haropa, alice");
    });
  });
});

describe("filterName", () => {
  it("is the team member, the title of the feature, or both", () => {
    expect(filterName(floor(), clients, ofAlice)).toBe("alice");
    expect(filterName(floor(), clients, ofBilling)).toBe("Billing");
    expect(filterName(floor(), clients, { featureId: 7, teamMember: "alice", clientChoice: null })).toBe("Billing, alice");
  });

  it("is the key of a client the configuration does not have", () => {
    expect(filterName(floor(), [], ofHaropa)).toBe("haropa");
  });

  it("leaves out a feature the snapshot does not have", () => {
    expect(filterName(floor(), clients, { featureId: 99, teamMember: null, clientChoice: null })).toBeNull();
    expect(filterName(floor(), clients, { featureId: 99, teamMember: "alice", clientChoice: null })).toBe("alice");
  });

  it("is null without a filter", () => {
    expect(filterName(floor(), clients, none)).toBeNull();
  });
});
