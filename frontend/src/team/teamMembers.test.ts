import { describe, expect, it } from "vitest";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { teamMembers } from "./teamMembers";

describe("teamMembers", () => {
  it("lists every assignee and reviewer once, sorted", () => {
    expect(teamMembers(sampleFloor as FloorSnapshot)).toEqual(["user-a", "user-b", "user-c", "user-d", "user-e"]);
  });

  it("is empty on an empty floor", () => {
    expect(teamMembers({ lines: [], features: [], released: 0, open: 0, parked: 0, off_floor: 0, ore: [] })).toEqual([]);
  });
});
