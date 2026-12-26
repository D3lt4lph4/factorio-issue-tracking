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
import type { Line } from "../api/generated/Line";
import type { LineFloor } from "../api/generated/LineFloor";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;
const floorSnapshot: FloorSnapshot = sampleFloor as FloorSnapshot;

function explanationOf({ lineKey, stepLabel }: { lineKey: string; stepLabel: string }): string {
  const step: Step = floorConfiguration.lines.find((line: Line): boolean => line.key === lineKey)!.steps.find((each: Step): boolean => each.label === stepLabel)!;
  const stationFloor: StationFloor = floorSnapshot.line_floors.find((line: LineFloor): boolean => line.key === lineKey)!.station_floors.find((each: StationFloor): boolean => each.step_label === stepLabel)!;
  return stationExplanation(floorConfiguration, { lineKey, step, stationFloor });
}

const DEVELOPMENT_LINE_INDEX: number = 3;

function emptyStationFloor(step: Step, stationState: StationState): StationFloor {
  return { step_label: step.label, station_state: stationState, belt_state: BeltState.Moving, floor_work_items: [], work_item_count_lacking_requirement: 0 };
}

function secondStepOf(lineKey: string): Step {
  return floorConfiguration.lines.find((line: Line): boolean => line.key === lineKey)!.steps[1]!;
}

describe("stationExplanation", (): void => {
  it("explains a bottleneck by its places against those waiting", (): void => {
    expect(explanationOf({ lineKey: "development", stepLabel: "dev::review" })).toBe(
      "It takes 2 at a time and 5 more are waiting. Everything before it backs up.",
    );
  });

  it("names the full station a blocked one feeds", (): void => {
    expect(explanationOf({ lineKey: "development", stepLabel: "dev::doing" })).toBe("Work finished here has nowhere to go: Review is full.");
  });

  it("names the line of the full station when it is another line", (): void => {
    const step: Step = secondStepOf("bugs");
    const blockedStationFloor: StationFloor = emptyStationFloor(step, StationState.Blocked);
    expect(stationExplanation(floorConfiguration, { lineKey: "bugs", step, stationFloor: blockedStationFloor })).toBe("Work finished here has nowhere to go: Doing in Development is full.");
  });

  it("points upstream for a starved station", (): void => {
    expect(explanationOf({ lineKey: "bugs", stepLabel: "bug::triage" })).toBe("Nothing is coming in. Look upstream for what holds the work back.");
  });

  it("points to the storage for an idle station", (): void => {
    const step: Step = floorConfiguration.lines[DEVELOPMENT_LINE_INDEX]!.steps[0]!;
    const idleStationFloor: StationFloor = emptyStationFloor(step, StationState.Idle);
    const storageFloor: StorageFloor = floorSnapshot.line_floors[DEVELOPMENT_LINE_INDEX]!.storage_floor!;
    expect(stationExplanation(floorConfiguration, { lineKey: "development", step, stationFloor: idleStationFloor, storageFloor })).toBe(
      `Nothing in work, although Backlog holds ${storageFloor.work_item_count} not started.`,
    );
  });

  it("counts the places in use of a running station and those waiting on its belt", (): void => {
    expect(explanationOf({ lineKey: "technical", stepLabel: "technical::validation" })).toBe("2 of 2 places in use, 1 waiting on the belt.");
  });

  it("says of a running station that nothing waits when its belt is empty", (): void => {
    expect(explanationOf({ lineKey: "functional", stepLabel: "functional::validation" })).toBe("1 of 2 places in use, nothing waiting on the belt.");
  });
});

describe("nextStep", (): void => {
  it("goes to the next step of the line", (): void => {
    expect(nextStep(floorConfiguration, { lineKey: "development", stepLabel: "dev::doing" })?.step.label).toBe("dev::review");
  });

  it("goes from the last step of a line to the line it feeds", (): void => {
    expect(nextStep(floorConfiguration, { lineKey: "bugs", stepLabel: "bug::analysis" })).toMatchObject({ lineName: "Development", sameLine: false });
  });

  it("goes nowhere from the last step of a line that ends", (): void => {
    expect(nextStep(floorConfiguration, { lineKey: "development", stepLabel: "dev::release" })).toBeNull();
  });
});

describe("lackingWords", (): void => {
  it("names both when the step requires a merge request and a reviewer", (): void => {
    expect(lackingWords(secondStepOf("development"))).toBe("lack a merge request or reviewer");
  });

  it("names the reviewer alone when the step requires only that", (): void => {
    expect(lackingWords({ ...secondStepOf("development"), requires: [StepRequirement.Reviewer] })).toBe("lack a reviewer");
  });
});
