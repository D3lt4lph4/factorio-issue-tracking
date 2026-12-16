import { describe, expect, it } from "vitest";
import { openSummary } from "./openSummary";

describe("openSummary", () => {
  it("counts the open work items, those on the lines and those on none", () => {
    expect(openSummary({ open: 592, parked: 0, off_floor: 379 })).toBe("592 open: 213 on the lines, 379 on none");
  });

  it("counts the parked work items apart, neither on the lines nor on none", () => {
    expect(openSummary({ open: 561, parked: 115, off_floor: 229 })).toBe("561 open: 217 on the lines, 115 parked, 229 on none");
    expect(openSummary({ open: 40, parked: 10, off_floor: 0 })).toBe("40 open: 30 on the lines, 10 parked");
  });

  it("says so when every open work item is on a line", () => {
    expect(openSummary({ open: 40, parked: 0, off_floor: 0 })).toBe("40 open, all on the lines");
    expect(openSummary({ open: 0, parked: 0, off_floor: 0 })).toBe("0 open, all on the lines");
  });
});
