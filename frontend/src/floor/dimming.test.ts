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
  features: [7],
  days_in_step: 1,
  expected_days: 2,
  tone: "within",
  schedule: "none",
  warnings: [],
  place: "in_work",
  merge_requests: [{ repository: "api", web_url: "https://gitlab.example/mr/1", reviewers: ["bob"] }],
};

describe("matchesFilters", () => {
  it("matches everything without filters", () => {
    expect(matchesFilters(item, { featureId: null, teamMember: null })).toBe(true);
  });

  it("matches the item's feature only", () => {
    expect(matchesFilters(item, { featureId: 7, teamMember: null })).toBe(true);
    expect(matchesFilters(item, { featureId: 8, teamMember: null })).toBe(false);
  });

  it("matches a team member as assignee or as reviewer", () => {
    expect(matchesFilters(item, { featureId: null, teamMember: "ann" })).toBe(true);
    expect(matchesFilters(item, { featureId: null, teamMember: "bob" })).toBe(true);
    expect(matchesFilters(item, { featureId: null, teamMember: "cid" })).toBe(false);
  });

  it("needs both filters to match when both are set", () => {
    expect(matchesFilters(item, { featureId: 7, teamMember: "bob" })).toBe(true);
    expect(matchesFilters(item, { featureId: 8, teamMember: "bob" })).toBe(false);
  });
});
