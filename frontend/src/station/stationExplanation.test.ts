import { describe, expect, it } from "vitest";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import sampleFactory from "../floor/layout/fixtures/sampleFactory.json";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { lackingWords, nextStep, stationExplanation } from "./stationExplanation";

const factory = sampleFactory as Factory;
const floor = sampleFloor as FloorSnapshot;

function explain(lineKey: string, stepLabel: string): string {
  const step = factory.lines.find((line) => line.key === lineKey)!.steps.find((each) => each.label === stepLabel)!;
  const station = floor.line_floors.find((line) => line.key === lineKey)!.station_floors.find((each) => each.step_label === stepLabel)!;
  return stationExplanation(factory, lineKey, step, station);
}

describe("stationExplanation", () => {
  it("explains a bottleneck with its places and how many wait", () => {
    expect(explain("development", "dev::review")).toBe(
      "It takes 2 at a time and 5 more are waiting. Everything before it backs up.",
    );
  });

  it("names the full station a blocked one feeds", () => {
    expect(explain("development", "dev::doing")).toBe("Work finished here has nowhere to go: Review is full.");
  });

  it("names the line of the full station when it is another line", () => {
    const step = factory.lines.find((line) => line.key === "bugs")!.steps[1]!;
    const blocked = { step_label: step.label, station_state: "blocked" as const, belt_state: "moving" as const, floor_items: [], work_item_count_lacking_requirement: 0 };
    expect(stationExplanation(factory, "bugs", step, blocked)).toBe("Work finished here has nowhere to go: Doing in Development is full.");
  });

  it("points upstream for a starved station", () => {
    expect(explain("bugs", "bug::triage")).toBe("Nothing is coming in. Look upstream for what holds the work back.");
  });

  it("points to the storage for an idle station", () => {
    const step = factory.lines[3]!.steps[0]!;
    const idle = { step_label: step.label, station_state: "idle" as const, belt_state: "moving" as const, floor_items: [], work_item_count_lacking_requirement: 0 };
    const storage = floor.line_floors[3]!.storage_floor!;
    expect(stationExplanation(factory, "development", step, idle, storage)).toBe(
      `Nothing in work, although Backlog holds ${storage.work_item_count} not started.`,
    );
  });

  it("counts places in use for a running station", () => {
    expect(explain("technical", "technical::validation")).toBe("2 of 2 places in use, 1 waiting on the belt.");
    expect(explain("functional", "functional::validation")).toBe("1 of 2 places in use, nothing waiting on the belt.");
  });
});

describe("nextStep", () => {
  it("goes to the next step of the line, then to the first step of the fed line", () => {
    expect(nextStep(factory, "development", "dev::doing")?.step.label).toBe("dev::review");
    expect(nextStep(factory, "bugs", "bug::analysis")).toMatchObject({ lineName: "Development", sameLine: false });
    expect(nextStep(factory, "development", "dev::release")).toBeNull();
  });
});

describe("lackingWords", () => {
  it("names what the step requires", () => {
    const review = factory.lines.find((line) => line.key === "development")!.steps[1]!;
    expect(lackingWords(review)).toBe("lack a merge request or reviewer");
    expect(lackingWords({ ...review, requires: ["reviewer"] })).toBe("lack a reviewer");
  });
});
