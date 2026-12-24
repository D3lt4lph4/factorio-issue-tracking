import { describe, expect, it } from "vitest";
import type { Rocket } from "../api/generated/Rocket";
import type { Silo } from "../api/generated/Silo";
import { launchLines, rocketName, siloHeadline } from "./rocketWords";

const december: Rocket = { title: "", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: 86 };
const october: Rocket = { title: "", start_date: "2026-10-25", due_date: "2026-11-21", work_item_count: 141 };
const september: Rocket = { title: "", start_date: "2026-09-27", due_date: "2026-10-24", work_item_count: 94 };

function silo(loading: Rocket | null, launched: Rocket[]): Silo {
  return { loading_rocket: loading, loading_rocket_items: [], launched_rockets: launched, closed_work_item_count: 1832 };
}

describe("rocketName", () => {
  it("is the title of the iteration when it has one", () => {
    expect(rocketName({ ...december, title: "Sprint 12" })).toBe("Sprint 12");
  });

  it("names an iteration without a title by its end date", () => {
    expect(rocketName(december)).toBe("Sprint to 19 Dec");
    expect(rocketName({ ...december, due_date: "2027-01-16" })).toBe("Sprint to 16 Jan");
  });
});

describe("siloHeadline", () => {
  it("says the rocket being loaded and how many items it carries", () => {
    expect(siloHeadline(silo(december, [october]), 1832)).toBe("Sprint to 19 Dec: 86 loaded");
  });

  it("says the total released when there is no rocket", () => {
    expect(siloHeadline(silo(null, []), 1832)).toBe("1832 released");
  });
});

describe("launchLines", () => {
  it("gives one line per launched rocket, in the order of the silo", () => {
    expect(launchLines(silo(december, [october, september]))).toEqual(["Launched 21 Nov: 141", "Launched 24 Oct: 94"]);
  });

  it("uses the title of a launched iteration that has one", () => {
    expect(launchLines(silo(null, [{ ...october, title: "Sprint 11" }]))).toEqual(["Sprint 11: 141"]);
  });

  it("is empty when nothing was launched", () => {
    expect(launchLines(silo(december, []))).toEqual([]);
  });
});
