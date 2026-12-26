import { describe, expect, it } from "vitest";
import { openSummary } from "./openSummary";

describe("openSummary", (): void => {
  it("splits the open work items between the lines and none", (): void => {
    expect(openSummary({ open_work_item_count: 592, parked_work_item_count: 0, off_floor_work_item_count: 379 })).toBe("592 open: 213 on the lines, 379 on none");
  });

  it("counts the parked work items apart, neither on the lines nor on none", (): void => {
    expect(openSummary({ open_work_item_count: 561, parked_work_item_count: 115, off_floor_work_item_count: 229 })).toBe("561 open: 217 on the lines, 115 parked, 229 on none");
  });

  it("leaves out the work items on none when there is none, the parked ones counted apart", (): void => {
    expect(openSummary({ open_work_item_count: 40, parked_work_item_count: 10, off_floor_work_item_count: 0 })).toBe("40 open: 30 on the lines, 10 parked");
  });

  it("names the filter before the counts", (): void => {
    expect(openSummary({ open_work_item_count: 14, parked_work_item_count: 3, off_floor_work_item_count: 3 }, "alice")).toBe("alice: 14 open: 8 on the lines, 3 parked, 3 on none");
  });

  it("names the filter when every open work item it matches is on a line", (): void => {
    expect(openSummary({ open_work_item_count: 4, parked_work_item_count: 0, off_floor_work_item_count: 0 }, "alice")).toBe("alice: 4 open, all on the lines");
  });

  it("says so when every open work item is on a line", (): void => {
    expect(openSummary({ open_work_item_count: 40, parked_work_item_count: 0, off_floor_work_item_count: 0 })).toBe("40 open, all on the lines");
  });

  it("says that all are on the lines when no work item is open", (): void => {
    expect(openSummary({ open_work_item_count: 0, parked_work_item_count: 0, off_floor_work_item_count: 0 })).toBe("0 open, all on the lines");
  });
});
