import { describe, expect, it } from "vitest";
import type { FloorWorkItem } from "../api/generated/FloorWorkItem";
import { AgeTone } from "../api/servedList/AgeTone";
import { WorkItemDeadlineStatus } from "../api/servedList/WorkItemDeadlineStatus";
import { WorkItemPlace } from "../api/servedList/WorkItemPlace";
import { NO_FEATURE } from "../feature/noFeature";
import { ClientChoiceKind } from "./ClientChoiceKind";
import { type WorkItemFilters, matchesFilters } from "./dimming";

const floorWorkItem: FloorWorkItem = {
  work_item_id: 1,
  iid: 1,
  project_path: "group/project",
  title: "Item",
  web_url: "https://gitlab.example/1",
  assignees: ["ann"],
  feature_ids: [7],
  client_key: "haropa",
  days_in_step: 1,
  expected_days: 2,
  age_tone: AgeTone.Within,
  work_item_deadline_status: WorkItemDeadlineStatus.NoDeadline,
  work_item_warnings: [],
  work_item_place: WorkItemPlace.InWork,
  work_item_merge_requests: [{ repository: "api", web_url: "https://gitlab.example/mr/1", reviewers: ["bob"] }],
};

describe("matchesFilters", () => {
  it("matches everything without filters", () => {
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: null, clientChoice: null })).toBe(true);
  });

  it("matches the work item's feature only", () => {
    expect(matchesFilters(floorWorkItem, { featureId: 7, teamMember: null, clientChoice: null })).toBe(true);
    expect(matchesFilters(floorWorkItem, { featureId: 8, teamMember: null, clientChoice: null })).toBe(false);
  });

  it("matches a team member as assignee or as reviewer", () => {
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: "ann", clientChoice: null })).toBe(true);
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: "bob", clientChoice: null })).toBe(true);
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: "cid", clientChoice: null })).toBe(false);
  });

  describe("the no-feature filter", () => {
    const withoutFeature: WorkItemFilters = { featureId: NO_FEATURE, teamMember: null, clientChoice: null };

    it("matches the work items of no feature only", () => {
      expect(matchesFilters({ ...floorWorkItem, feature_ids: [] }, withoutFeature)).toBe(true);
      expect(matchesFilters(floorWorkItem, withoutFeature)).toBe(false);
    });

    it("is joined with the team member filter", () => {
      expect(matchesFilters({ ...floorWorkItem, feature_ids: [] }, { ...withoutFeature, teamMember: "ann" })).toBe(true);
      expect(matchesFilters({ ...floorWorkItem, feature_ids: [] }, { ...withoutFeature, teamMember: "cid" })).toBe(false);
    });
  });

  describe("the client filter", () => {
    const ofAnyClient: WorkItemFilters = { featureId: null, teamMember: null, clientChoice: { kind: ClientChoiceKind.Any } };
    const of = (key: string): WorkItemFilters => ({ featureId: null, teamMember: null, clientChoice: { kind: ClientChoiceKind.One, key } });

    it("matches the work items of any client", () => {
      expect(matchesFilters(floorWorkItem, ofAnyClient)).toBe(true);
      expect(matchesFilters({ ...floorWorkItem, client_key: null }, ofAnyClient)).toBe(false);
    });

    it("matches the work items of one client only", () => {
      expect(matchesFilters(floorWorkItem, of("haropa"))).toBe(true);
      expect(matchesFilters(floorWorkItem, of("rouen"))).toBe(false);
      expect(matchesFilters({ ...floorWorkItem, client_key: null }, of("haropa"))).toBe(false);
    });
  });

  it("needs both filters to match when both are set", () => {
    expect(matchesFilters(floorWorkItem, { featureId: 7, teamMember: "bob", clientChoice: null })).toBe(true);
    expect(matchesFilters(floorWorkItem, { featureId: 8, teamMember: "bob", clientChoice: null })).toBe(false);
  });
});
