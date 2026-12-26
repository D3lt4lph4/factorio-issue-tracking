import { describe, expect, it } from "vitest";
import type { Rocket } from "../api/generated/Rocket";
import type { Silo } from "../api/generated/Silo";
import { launchLines, rocketName, siloHeadline } from "./rocketWords";

const decemberRocket: Rocket = { title: "", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: 86 };
const octoberRocket: Rocket = { title: "", start_date: "2026-10-25", due_date: "2026-11-21", work_item_count: 141 };
const septemberRocket: Rocket = { title: "", start_date: "2026-09-27", due_date: "2026-10-24", work_item_count: 94 };

function siloWithRockets(loadingRocket: Rocket | null, launchedRockets: Rocket[]): Silo {
  return { loading_rocket: loadingRocket, loading_rocket_work_items: [], launched_rockets: launchedRockets, closed_work_item_count: 1832 };
}

describe("rocketName", () => {
  it("is the title of the iteration when it has one", () => {
    expect(rocketName({ ...decemberRocket, title: "Sprint 12" })).toBe("Sprint 12");
  });

  it("names an iteration without a title by its end date", () => {
    expect(rocketName(decemberRocket)).toBe("Sprint to 19 Dec");
    expect(rocketName({ ...decemberRocket, due_date: "2027-01-16" })).toBe("Sprint to 16 Jan");
  });
});

describe("siloHeadline", () => {
  it("says how many work items the rocket being loaded carries", () => {
    expect(siloHeadline(siloWithRockets(decemberRocket, [octoberRocket]), 1832)).toBe("Sprint to 19 Dec: 86 loaded");
  });

  it("says the total released when there is no rocket", () => {
    expect(siloHeadline(siloWithRockets(null, []), 1832)).toBe("1832 released");
  });
});

describe("launchLines", () => {
  it("gives one line per launched rocket, in the order of the silo", () => {
    expect(launchLines(siloWithRockets(decemberRocket, [octoberRocket, septemberRocket]))).toEqual(["Launched 21 Nov: 141", "Launched 24 Oct: 94"]);
  });

  it("uses the title of a launched iteration that has one", () => {
    expect(launchLines(siloWithRockets(null, [{ ...octoberRocket, title: "Sprint 11" }]))).toEqual(["Sprint 11: 141"]);
  });

  it("is empty when nothing was launched", () => {
    expect(launchLines(siloWithRockets(decemberRocket, []))).toEqual([]);
  });
});
