import { describe, expect, it } from "vitest";
import type { Rocket } from "../api/generated/Rocket";
import type { Silo } from "../api/generated/Silo";
import { launchLines, rocketName, siloHeadline } from "./rocketWords";

const decemberRocket: Rocket = { title: "", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: 86 };
const octoberRocket: Rocket = { title: "", start_date: "2026-10-25", due_date: "2026-11-21", work_item_count: 141 };
const septemberRocket: Rocket = { title: "", start_date: "2026-09-27", due_date: "2026-10-24", work_item_count: 94 };

const RELEASED_WORK_ITEM_COUNT: number = 1832;

function siloWithRockets(loadingRocket: Rocket | null, launchedRockets: Rocket[]): Silo {
  return { loading_rocket: loadingRocket, loading_rocket_work_items: [], launched_rockets: launchedRockets, closed_work_item_count: RELEASED_WORK_ITEM_COUNT };
}

describe("rocketName", (): void => {
  it("is the title of the iteration when it has one", (): void => {
    expect(rocketName({ ...decemberRocket, title: "Sprint 12" })).toBe("Sprint 12");
  });

  it("names an iteration without a title by its end date", (): void => {
    expect(rocketName(decemberRocket)).toBe("Sprint to 19 Dec");
    expect(rocketName({ ...decemberRocket, due_date: "2027-01-16" })).toBe("Sprint to 16 Jan");
  });
});

describe("siloHeadline", (): void => {
  it("says how many work items the rocket being loaded carries", (): void => {
    expect(siloHeadline(siloWithRockets(decemberRocket, [octoberRocket]), RELEASED_WORK_ITEM_COUNT)).toBe(`Sprint to 19 Dec: ${decemberRocket.work_item_count} loaded`);
  });

  it("says the total released when there is no rocket", (): void => {
    expect(siloHeadline(siloWithRockets(null, []), RELEASED_WORK_ITEM_COUNT)).toBe(`${RELEASED_WORK_ITEM_COUNT} released`);
  });
});

describe("launchLines", (): void => {
  it("gives one line per launched rocket, in the order of the silo", (): void => {
    expect(launchLines(siloWithRockets(decemberRocket, [octoberRocket, septemberRocket]))).toEqual(["Launched 21 Nov: 141", "Launched 24 Oct: 94"]);
  });

  it("uses the title of a launched iteration that has one", (): void => {
    expect(launchLines(siloWithRockets(null, [{ ...octoberRocket, title: "Sprint 11" }]))).toEqual(["Sprint 11: 141"]);
  });

  it("is empty when nothing was launched", (): void => {
    expect(launchLines(siloWithRockets(decemberRocket, []))).toEqual([]);
  });
});
