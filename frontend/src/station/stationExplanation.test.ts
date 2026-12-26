import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StationFloor } from "../api/generated/StationFloor";
import type { Step } from "../api/generated/Step";
import type { StorageFloor } from "../api/generated/StorageFloor";
import { BeltState } from "../api/servedList/BeltState";
import { StationState } from "../api/servedList/StationState";
import { StepRequirement } from "../api/servedList/StepRequirement";
import sampleFloorConfiguration from "../floor/layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../floor/layout/fixtures/sampleFloor.json";
import { lackingWords, nextStep, stationExplanation } from "./stationExplanation";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;
const floorSnapshot: FloorSnapshot = sampleFloor as FloorSnapshot;

function explanationOf({ lineKey, stepLabel }: { lineKey: string; stepLabel: string }): string {
  const step: Step = floorConfiguration.lines.find((line) => line.key === lineKey)!.steps.find((each) => each.label === stepLabel)!;
  const stationFloor: StationFloor = floorSnapshot.line_floors.find((line) => line.key === lineKey)!.station_floors.find((each) => each.step_label === stepLabel)!;
  return stationExplanation(floorConfiguration, { lineKey, step, stationFloor });
}

describe("stationExplanation", () => {
  it("explains a bottleneck by its places against those waiting", () => {
    expect(explanationOf({ lineKey: "development", stepLabel: "dev::review" })).toBe(
      "It takes 2 at a time and 5 more are waiting. Everything before it backs up.",
    );
  });

  it("names the full station a blocked one feeds", () => {
    expect(explanationOf({ lineKey: "development", stepLabel: "dev::doing" })).toBe("Work finished here has nowhere to go: Review is full.");
  });

  it("names the line of the full station when it is another line", () => {
    const step: Step = floorConfiguration.lines.find((line) => line.key === "bugs")!.steps[1]!;
    const blocked: StationFloor = { step_label: step.label, station_state: StationState.Blocked, belt_state: BeltState.Moving, floor_work_items: [], work_item_count_lacking_requirement: 0 };
    expect(stationExplanation(floorConfiguration, { lineKey: "bugs", step, stationFloor: blocked })).toBe("Work finished here has nowhere to go: Doing in Development is full.");
  });

  it("points upstream for a starved station", () => {
    expect(explanationOf({ lineKey: "bugs", stepLabel: "bug::triage" })).toBe("Nothing is coming in. Look upstream for what holds the work back.");
  });

  it("points to the storage for an idle station", () => {
    const step: Step = floorConfiguration.lines[3]!.steps[0]!;
    const idle: StationFloor = { step_label: step.label, station_state: StationState.Idle, belt_state: BeltState.Moving, floor_work_items: [], work_item_count_lacking_requirement: 0 };
    const storageFloor: StorageFloor = floorSnapshot.line_floors[3]!.storage_floor!;
    expect(stationExplanation(floorConfiguration, { lineKey: "development", step, stationFloor: idle, storageFloor })).toBe(
      `Nothing in work, although Backlog holds ${storageFloor.work_item_count} not started.`,
    );
  });

  it("counts places in use for a running station", () => {
    expect(explanationOf({ lineKey: "technical", stepLabel: "technical::validation" })).toBe("2 of 2 places in use, 1 waiting on the belt.");
    expect(explanationOf({ lineKey: "functional", stepLabel: "functional::validation" })).toBe("1 of 2 places in use, nothing waiting on the belt.");
  });
});

describe("nextStep", () => {
  it("goes to the next step of the line, then to the first step of the fed line", () => {
    expect(nextStep(floorConfiguration, { lineKey: "development", stepLabel: "dev::doing" })?.step.label).toBe("dev::review");
    expect(nextStep(floorConfiguration, { lineKey: "bugs", stepLabel: "bug::analysis" })).toMatchObject({ lineName: "Development", sameLine: false });
    expect(nextStep(floorConfiguration, { lineKey: "development", stepLabel: "dev::release" })).toBeNull();
  });
});

describe("lackingWords", () => {
  it("names what the step requires", () => {
    const reviewStep: Step = floorConfiguration.lines.find((line) => line.key === "development")!.steps[1]!;
    expect(lackingWords(reviewStep)).toBe("lack a merge request or reviewer");
    expect(lackingWords({ ...reviewStep, requires: [StepRequirement.Reviewer] })).toBe("lack a reviewer");
  });
});
