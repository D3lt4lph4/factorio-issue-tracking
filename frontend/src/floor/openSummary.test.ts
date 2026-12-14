import { describe, expect, it } from "vitest";
import { openSummary } from "./openSummary";

describe("openSummary", () => {
  it("counts the open work items, those on the lines and those on none", () => {
    expect(openSummary({ open: 592, off_floor: 379 })).toBe("592 open: 213 on the lines, 379 on none");
  });

  it("says so when every open work item is on a line", () => {
    expect(openSummary({ open: 40, off_floor: 0 })).toBe("40 open, all on the lines");
    expect(openSummary({ open: 0, off_floor: 0 })).toBe("0 open, all on the lines");
  });
});
