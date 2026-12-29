import { describe, expect, it } from "vitest";
import type { Client } from "../api/generated/Client";
import type { FloorWorkItem } from "../api/generated/FloorWorkItem";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { LineFloor } from "../api/generated/LineFloor";
import type { Silo } from "../api/generated/Silo";
import type { StoredWorkItem } from "../api/generated/StoredWorkItem";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { BeltState } from "../api/servedList/BeltState";
import { StationState } from "../api/servedList/StationState";
import type { OreWorkItem } from "../api/generated/OreWorkItem";
import { madeUpOreWorkItem } from "../stray/fixtures/oreWorkItem";
import { madeUpStrayWorkItem } from "../stray/fixtures/strayWorkItem";
import { ClientChoiceKind } from "./ClientChoiceKind";
import { FeatureChoiceKind } from "./FeatureChoiceKind";
import type { WorkItemFilters } from "./dimming";
import { filterName, matchedLoadingWorkItemCount, matchedWorkItemCount, openWorkItemCounts } from "./filteredCounts";
import { madeUpFloorWorkItem } from "./fixtures/floorWorkItem";
import type { RocketWorkItem } from "../api/generated/RocketWorkItem";

const BILLING_FEATURE_ID: string = "7";
const UNKNOWN_FEATURE_ID: string = "99";

const noFilters: WorkItemFilters = { featureChoice: null, teamMember: null, clientChoice: null };
const filtersOfAlice: WorkItemFilters = { featureChoice: null, teamMember: "alice", clientChoice: null };
const filtersOfBilling: WorkItemFilters = { featureChoice: { kind: FeatureChoiceKind.One, featureId: BILLING_FEATURE_ID }, teamMember: null, clientChoice: null };

function floorWorkItem(id: number, { assignees, featureIds = [], reviewers = [] }: { assignees: string[]; featureIds?: string[]; reviewers?: string[] }): FloorWorkItem {
  return madeUpFloorWorkItem(id, {
    assignees,
    feature_ids: featureIds,
    work_item_merge_requests: reviewers.length > 0 ? [{ repository: "api", web_url: "https://gitlab.example/mr", reviewers }] : [],
  });
}

function oreWorkItem(id: number, { assignees, featureIds = [] }: { assignees: string[]; featureIds?: string[] }): OreWorkItem {
  return madeUpOreWorkItem(id, { assignees, feature_ids: featureIds });
}

function strayWorkItem(id: number, { assignees, featureIds = [] }: { assignees: string[]; featureIds?: string[] }): StrayWorkItem {
  return madeUpStrayWorkItem(id, { assignees, feature_ids: featureIds });
}

const clients: Client[] = [
  { key: "haropa", name: "Haropa", label: "Haropa", projects: [] },
  { key: "rouen", name: "Rouen", label: "Rouen", projects: [] },
];
const filtersWithoutFeature: WorkItemFilters = { featureChoice: { kind: FeatureChoiceKind.None }, teamMember: null, clientChoice: null };
const filtersOfAnyClient: WorkItemFilters = { featureChoice: null, teamMember: null, clientChoice: { kind: ClientChoiceKind.Any } };
const filtersOfHaropa: WorkItemFilters = { featureChoice: null, teamMember: null, clientChoice: { kind: ClientChoiceKind.One, key: "haropa" } };

/** The floor where item 1 (at the station) and item 20 (spilled) are of Haropa, and item 10 (stored) of Rouen. */
function floorWithClients(): FloorSnapshot {
  const floorSnapshot: FloorSnapshot = floor();
  const lineFloor: LineFloor = floorSnapshot.line_floors[0]!;
  lineFloor.station_floors[0]!.floor_work_items[0]!.client_key = "haropa";
  lineFloor.spilled_work_items[0]!.client_key = "haropa";
  lineFloor.storage_floor!.stored_work_items[0]!.client_key = "rouen";
  return floorSnapshot;
}

const silo: Silo = {
  loading_rocket: { title: "Sprint 12", start_date: "2026-12-07", due_date: "2026-12-18", work_item_count: 3 },
  loading_rocket_work_items: ["alice", "bruno", "alice"].map((assignee: string, index: number): RocketWorkItem => ({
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
        station_state: StationState.Running,
        belt_state: BeltState.Moving,
        floor_work_items: [floorWorkItem(1, { assignees: ["alice"], featureIds: [BILLING_FEATURE_ID] }), floorWorkItem(2, { assignees: ["bruno"], featureIds: [BILLING_FEATURE_ID], reviewers: ["alice"] }), floorWorkItem(3, { assignees: ["bruno"] })],
        work_item_count_lacking_requirement: 0,
      },
    ],
    exit_counts: [],
    released_work_item_count: 0,
    silo,
    spilled_work_items: [strayWorkItem(20, { assignees: ["alice"] }), strayWorkItem(21, { assignees: [] })],
    parked_tank_floors: [{ name: "Stale", label: "dev::stale", stray_work_items: [strayWorkItem(30, { assignees: ["alice"], featureIds: [BILLING_FEATURE_ID] }), strayWorkItem(31, { assignees: ["bruno"] })] }],
    storage_floor: {
      name: "Backlog",
      label: "dev::backlog",
      capacity: null,
      work_item_count: 2,
      is_overflowing: false,
      stored_work_items: [{ ...strayWorkItem(10, { assignees: ["alice"] }), priority: null, work_item_warnings: [] }, { ...strayWorkItem(11, { assignees: ["bruno"], featureIds: [BILLING_FEATURE_ID] }), priority: null, work_item_warnings: [] }] as unknown as StoredWorkItem[],
    },
  };
  return {
    line_floors: [lineFloor],
    feature_progresses: [{ feature_id: BILLING_FEATURE_ID, title: "Billing", web_url: null, released_work_item_count: 0, open_work_item_count: 4, not_started_work_item_count: 2, stuck_at: null }],
    released_work_item_count: 0,
    open_work_item_count: 11,
    parked_work_item_count: 2,
    off_floor_work_item_count: 4,
    ore_patches: [{ name: "support", work_item_count: 2, ore_work_items: [oreWorkItem(40, { assignees: ["alice"] }), oreWorkItem(41, { assignees: ["bruno"], featureIds: [BILLING_FEATURE_ID] })] }],
  };
}

describe("matchedCount", (): void => {
  it("is null without a filter: the place shows its own total", (): void => {
    expect(matchedWorkItemCount(floor().line_floors[0]!.station_floors[0]!.floor_work_items, noFilters)).toBeNull();
  });

  it("counts the work items of a station assigned to the team member or reviewed by them", (): void => {
    expect(matchedWorkItemCount(floor().line_floors[0]!.station_floors[0]!.floor_work_items, filtersOfAlice)).toBe(2);
  });

  describe("the places other than stations", (): void => {
    const lineFloor: LineFloor = floor().line_floors[0]!;

    it("count the matching work items of a storage", (): void => {
      expect(matchedWorkItemCount(lineFloor.storage_floor!.stored_work_items, filtersOfAlice)).toBe(1);
    });

    it("count the matching work items of a parked tank", (): void => {
      expect(matchedWorkItemCount(lineFloor.parked_tank_floors[0]!.stray_work_items, filtersOfAlice)).toBe(1);
    });

    it("count the matching spilled work items", (): void => {
      expect(matchedWorkItemCount(lineFloor.spilled_work_items, filtersOfAlice)).toBe(1);
    });

    it("count the matching work items of an ore patch", (): void => {
      expect(matchedWorkItemCount(floor().ore_patches[0]!.ore_work_items, filtersOfAlice)).toBe(1);
    });
  });

  describe("the feature filter", (): void => {
    const lineFloor: LineFloor = floor().line_floors[0]!;

    it("counts the work items of the feature, at a station, in a parked tank and in an ore patch", (): void => {
      expect(matchedWorkItemCount(lineFloor.station_floors[0]!.floor_work_items, filtersOfBilling)).toBe(2);
      expect(matchedWorkItemCount(lineFloor.parked_tank_floors[0]!.stray_work_items, filtersOfBilling)).toBe(1);
      expect(matchedWorkItemCount(floor().ore_patches[0]!.ore_work_items, filtersOfBilling)).toBe(1);
    });

    it("counts only what the team member filter matches too", (): void => {
      expect(matchedWorkItemCount(lineFloor.station_floors[0]!.floor_work_items, { featureChoice: { kind: FeatureChoiceKind.One, featureId: BILLING_FEATURE_ID }, teamMember: "bruno", clientChoice: null })).toBe(1);
      expect(matchedWorkItemCount(floor().ore_patches[0]!.ore_work_items, { featureChoice: { kind: FeatureChoiceKind.One, featureId: BILLING_FEATURE_ID }, teamMember: "alice", clientChoice: null })).toBe(0);
    });
  });
});

describe("loadedCount", (): void => {
  it("counts the work items of the rocket being loaded that are assigned to the team member", (): void => {
    expect(matchedLoadingWorkItemCount(silo, filtersOfAlice)).toBe(2);
  });

  it("counts nothing loaded for a team member assigned to none of its work items", (): void => {
    expect(matchedLoadingWorkItemCount(silo, { featureChoice: null, teamMember: "chloe", clientChoice: null })).toBe(0);
  });

  describe("has no count of its own to show", (): void => {
    it("is null without a team member", (): void => {
      expect(matchedLoadingWorkItemCount(silo, noFilters)).toBeNull();
      expect(matchedLoadingWorkItemCount(silo, filtersOfBilling)).toBeNull();
    });

    it("is null when no rocket is being loaded", (): void => {
      expect(matchedLoadingWorkItemCount({ ...silo, loading_rocket: null, loading_rocket_work_items: [] }, filtersOfAlice)).toBeNull();
    });
  });
});

describe("openCounts", (): void => {
  it("gives the counts of the snapshot without a filter", (): void => {
    expect(openWorkItemCounts(floor(), noFilters)).toEqual({ open_work_item_count: 11, parked_work_item_count: 2, off_floor_work_item_count: 4 });
  });

  it("counts the open work items of the team member wherever they are", (): void => {
    // At the station 2, stored 1, parked 1, spilled 1, ore 1.
    expect(openWorkItemCounts(floor(), filtersOfAlice)).toEqual({ open_work_item_count: 6, parked_work_item_count: 1, off_floor_work_item_count: 2 });
  });

  it("counts the open work items of the feature wherever they are", (): void => {
    // At the station 2, stored 1, parked 1, ore 1.
    expect(openWorkItemCounts(floor(), filtersOfBilling)).toEqual({ open_work_item_count: 5, parked_work_item_count: 1, off_floor_work_item_count: 1 });
  });
});

describe("openCounts with the no-feature and client filters", (): void => {
  it("counts the open work items belonging to no feature", (): void => {
    // Without a feature: 1 at the station, 1 stored, 1 parked, 2 spilled, 1 ore.
    expect(openWorkItemCounts(floor(), filtersWithoutFeature)).toEqual({ open_work_item_count: 6, parked_work_item_count: 1, off_floor_work_item_count: 3 });
  });

  it("counts the open work items of any client", (): void => {
    expect(openWorkItemCounts(floorWithClients(), filtersOfAnyClient)).toEqual({ open_work_item_count: 3, parked_work_item_count: 0, off_floor_work_item_count: 1 });
  });

  it("counts the open work items of one client", (): void => {
    expect(openWorkItemCounts(floorWithClients(), filtersOfHaropa)).toEqual({ open_work_item_count: 2, parked_work_item_count: 0, off_floor_work_item_count: 1 });
  });

  it("counts in a storage nothing of a client none of its work items is of", (): void => {
    expect(matchedWorkItemCount(floorWithClients().line_floors[0]!.storage_floor!.stored_work_items, filtersOfHaropa)).toBe(0);
  });
});

describe("filterName with the no-feature and client filters", (): void => {
  describe("names each kind of filter", (): void => {
    it("names the no-feature filter", (): void => {
      expect(filterName(floor(), clients, filtersWithoutFeature)).toBe("No epic");
    });

    it("names the filter on any client", (): void => {
      expect(filterName(floor(), clients, filtersOfAnyClient)).toBe("Any client");
    });

    it("names a client by its name", (): void => {
      expect(filterName(floor(), clients, filtersOfHaropa)).toBe("Haropa");
    });

    it("joins the client to the team member", (): void => {
      expect(filterName(floor(), clients, { ...filtersOfHaropa, teamMember: "alice" })).toBe("Haropa, alice");
    });
  });
});

describe("filterName", (): void => {
  it("is the name of the team member", (): void => {
    expect(filterName(floor(), clients, filtersOfAlice)).toBe("alice");
  });

  it("is the title of the feature", (): void => {
    expect(filterName(floor(), clients, filtersOfBilling)).toBe("Billing");
  });

  it("is the title of the feature then the team member when both are filtered", (): void => {
    expect(filterName(floor(), clients, { featureChoice: { kind: FeatureChoiceKind.One, featureId: BILLING_FEATURE_ID }, teamMember: "alice", clientChoice: null })).toBe("Billing, alice");
  });

  it("is the key of a client the configuration does not have", (): void => {
    expect(filterName(floor(), [], filtersOfHaropa)).toBe("haropa");
  });

  it("is null for a feature the snapshot does not have", (): void => {
    expect(filterName(floor(), clients, { featureChoice: { kind: FeatureChoiceKind.One, featureId: UNKNOWN_FEATURE_ID }, teamMember: null, clientChoice: null })).toBeNull();
  });

  it("leaves out a feature the snapshot does not have, keeping the team member", (): void => {
    expect(filterName(floor(), clients, { featureChoice: { kind: FeatureChoiceKind.One, featureId: UNKNOWN_FEATURE_ID }, teamMember: "alice", clientChoice: null })).toBe("alice");
  });

  it("is null without a filter", (): void => {
    expect(filterName(floor(), clients, noFilters)).toBeNull();
  });
});
