import { describe, expect, it } from "vitest";
import type { FloorWorkItem } from "../api/generated/FloorWorkItem";
import { NO_FEATURE } from "../feature/noFeature";
import { ClientChoiceKind } from "./ClientChoiceKind";
import { type WorkItemFilters, matchesFilters } from "./dimming";
import { madeUpFloorWorkItem } from "./fixtures/floorWorkItem";

const ITS_FEATURE_ID: number = 7;
const OTHER_FEATURE_ID: number = 8;
const ASSIGNEE: string = "ann";
const REVIEWER: string = "bob";
const SOMEONE_ELSE: string = "cid";
const ITS_CLIENT_KEY: string = "haropa";
const OTHER_CLIENT_KEY: string = "rouen";

/** A work item of one feature and one client, with one assignee and one reviewer: all the filters look at. */
const floorWorkItem: FloorWorkItem = madeUpFloorWorkItem(1, {
  assignees: [ASSIGNEE],
  feature_ids: [ITS_FEATURE_ID],
  client_key: ITS_CLIENT_KEY,
  work_item_merge_requests: [{ repository: "api", web_url: "https://gitlab.example/mr/1", reviewers: [REVIEWER] }],
});

describe("matchesFilters", (): void => {
  it("matches everything without filters", (): void => {
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: null, clientChoice: null })).toBe(true);
  });

  it("matches the work item's feature only", (): void => {
    expect(matchesFilters(floorWorkItem, { featureId: ITS_FEATURE_ID, teamMember: null, clientChoice: null })).toBe(true);
    expect(matchesFilters(floorWorkItem, { featureId: OTHER_FEATURE_ID, teamMember: null, clientChoice: null })).toBe(false);
  });

  it("matches a team member who is its assignee", (): void => {
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: ASSIGNEE, clientChoice: null })).toBe(true);
  });

  it("matches a team member who reviews one of its merge requests", (): void => {
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: REVIEWER, clientChoice: null })).toBe(true);
  });

  it("does not match a team member who is neither assignee nor reviewer", (): void => {
    expect(matchesFilters(floorWorkItem, { featureId: null, teamMember: SOMEONE_ELSE, clientChoice: null })).toBe(false);
  });

  describe("the no-feature filter", (): void => {
    const filtersWithoutFeature: WorkItemFilters = { featureId: NO_FEATURE, teamMember: null, clientChoice: null };

    it("matches the work items of no feature only", (): void => {
      expect(matchesFilters({ ...floorWorkItem, feature_ids: [] }, filtersWithoutFeature)).toBe(true);
      expect(matchesFilters(floorWorkItem, filtersWithoutFeature)).toBe(false);
    });

    it("is joined with the team member filter", (): void => {
      expect(matchesFilters({ ...floorWorkItem, feature_ids: [] }, { ...filtersWithoutFeature, teamMember: ASSIGNEE })).toBe(true);
      expect(matchesFilters({ ...floorWorkItem, feature_ids: [] }, { ...filtersWithoutFeature, teamMember: SOMEONE_ELSE })).toBe(false);
    });
  });

  describe("the client filter", (): void => {
    const filtersOfAnyClient: WorkItemFilters = { featureId: null, teamMember: null, clientChoice: { kind: ClientChoiceKind.Any } };
    const of = (key: string): WorkItemFilters => ({ featureId: null, teamMember: null, clientChoice: { kind: ClientChoiceKind.One, key } });

    it("matches the work items of any client", (): void => {
      expect(matchesFilters(floorWorkItem, filtersOfAnyClient)).toBe(true);
      expect(matchesFilters({ ...floorWorkItem, client_key: null }, filtersOfAnyClient)).toBe(false);
    });

    it("matches the work items of one client only", (): void => {
      expect(matchesFilters(floorWorkItem, of(ITS_CLIENT_KEY))).toBe(true);
      expect(matchesFilters(floorWorkItem, of(OTHER_CLIENT_KEY))).toBe(false);
      expect(matchesFilters({ ...floorWorkItem, client_key: null }, of(ITS_CLIENT_KEY))).toBe(false);
    });
  });

  it("needs both filters to match when both are set", (): void => {
    expect(matchesFilters(floorWorkItem, { featureId: ITS_FEATURE_ID, teamMember: REVIEWER, clientChoice: null })).toBe(true);
    expect(matchesFilters(floorWorkItem, { featureId: OTHER_FEATURE_ID, teamMember: REVIEWER, clientChoice: null })).toBe(false);
  });
});
