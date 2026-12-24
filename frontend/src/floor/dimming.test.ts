import { describe, expect, it } from "vitest";
import type { FloorItem } from "../api/generated/FloorItem";
import { matchesFilters } from "./dimming";

const item: FloorItem = {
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
  item_schedule: "none",
  item_warnings: [],
  item_place: "in_work",
  item_merge_requests: [{ repository: "api", web_url: "https://gitlab.example/mr/1", reviewers: ["bob"] }],
};

describe("matchesFilters", () => {
  it("matches everything without filters", () => {
    expect(matchesFilters(item, { featureId: null, teamMember: null, client: null })).toBe(true);
  });

  it("matches the item's feature only", () => {
    expect(matchesFilters(item, { featureId: 7, teamMember: null, client: null })).toBe(true);
    expect(matchesFilters(item, { featureId: 8, teamMember: null, client: null })).toBe(false);
  });

  it("matches a team member as assignee or as reviewer", () => {
    expect(matchesFilters(item, { featureId: null, teamMember: "ann", client: null })).toBe(true);
    expect(matchesFilters(item, { featureId: null, teamMember: "bob", client: null })).toBe(true);
    expect(matchesFilters(item, { featureId: null, teamMember: "cid", client: null })).toBe(false);
  });

  it("matches the items of no feature with the no-feature filter", () => {
    const withoutFeature = { featureId: "none" as const, teamMember: null, client: null };
    expect(matchesFilters({ ...item, feature_ids: [] }, withoutFeature)).toBe(true);
    expect(matchesFilters(item, withoutFeature)).toBe(false);
    expect(matchesFilters({ ...item, feature_ids: [] }, { ...withoutFeature, teamMember: "ann" })).toBe(true);
    expect(matchesFilters({ ...item, feature_ids: [] }, { ...withoutFeature, teamMember: "cid" })).toBe(false);
  });

  it("matches the items of any client, or of one client only", () => {
    const ofAnyClient = { featureId: null, teamMember: null, client: { kind: "any" as const } };
    expect(matchesFilters(item, ofAnyClient)).toBe(true);
    expect(matchesFilters({ ...item, client_key: null }, ofAnyClient)).toBe(false);
    const of = (key: string) => ({ featureId: null, teamMember: null, client: { kind: "one" as const, key } });
    expect(matchesFilters(item, of("haropa"))).toBe(true);
    expect(matchesFilters(item, of("rouen"))).toBe(false);
    expect(matchesFilters({ ...item, client_key: null }, of("haropa"))).toBe(false);
  });

  it("needs both filters to match when both are set", () => {
    expect(matchesFilters(item, { featureId: 7, teamMember: "bob", client: null })).toBe(true);
    expect(matchesFilters(item, { featureId: 8, teamMember: "bob", client: null })).toBe(false);
  });
});
