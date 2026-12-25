import { describe, expect, it } from "vitest";
import type { FloorItem } from "../api/generated/FloorItem";
import { matchesFilters } from "./dimming";

const floorItem: FloorItem = {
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
  age_tone: "within",
  work_item_deadline_status: "none",
  item_warnings: [],
  item_place: "in_work",
  item_merge_requests: [{ repository: "api", web_url: "https://gitlab.example/mr/1", reviewers: ["bob"] }],
};

describe("matchesFilters", () => {
  it("matches everything without filters", () => {
    expect(matchesFilters(floorItem, { featureId: null, teamMember: null, clientChoice: null })).toBe(true);
  });

  it("matches the item's feature only", () => {
    expect(matchesFilters(floorItem, { featureId: 7, teamMember: null, clientChoice: null })).toBe(true);
    expect(matchesFilters(floorItem, { featureId: 8, teamMember: null, clientChoice: null })).toBe(false);
  });

  it("matches a team member as assignee or as reviewer", () => {
    expect(matchesFilters(floorItem, { featureId: null, teamMember: "ann", clientChoice: null })).toBe(true);
    expect(matchesFilters(floorItem, { featureId: null, teamMember: "bob", clientChoice: null })).toBe(true);
    expect(matchesFilters(floorItem, { featureId: null, teamMember: "cid", clientChoice: null })).toBe(false);
  });

  describe("the no-feature filter", () => {
    const withoutFeature = { featureId: "none" as const, teamMember: null, clientChoice: null };

    it("matches the items of no feature only", () => {
      expect(matchesFilters({ ...floorItem, feature_ids: [] }, withoutFeature)).toBe(true);
      expect(matchesFilters(floorItem, withoutFeature)).toBe(false);
    });

    it("is joined with the team member filter", () => {
      expect(matchesFilters({ ...floorItem, feature_ids: [] }, { ...withoutFeature, teamMember: "ann" })).toBe(true);
      expect(matchesFilters({ ...floorItem, feature_ids: [] }, { ...withoutFeature, teamMember: "cid" })).toBe(false);
    });
  });

  describe("the client filter", () => {
    const ofAnyClient = { featureId: null, teamMember: null, clientChoice: { kind: "any" as const } };
    const of = (key: string) => ({ featureId: null, teamMember: null, clientChoice: { kind: "one" as const, key } });

    it("matches the items of any client", () => {
      expect(matchesFilters(floorItem, ofAnyClient)).toBe(true);
      expect(matchesFilters({ ...floorItem, client_key: null }, ofAnyClient)).toBe(false);
    });

    it("matches the items of one client only", () => {
      expect(matchesFilters(floorItem, of("haropa"))).toBe(true);
      expect(matchesFilters(floorItem, of("rouen"))).toBe(false);
      expect(matchesFilters({ ...floorItem, client_key: null }, of("haropa"))).toBe(false);
    });
  });

  it("needs both filters to match when both are set", () => {
    expect(matchesFilters(floorItem, { featureId: 7, teamMember: "bob", clientChoice: null })).toBe(true);
    expect(matchesFilters(floorItem, { featureId: 8, teamMember: "bob", clientChoice: null })).toBe(false);
  });
});
