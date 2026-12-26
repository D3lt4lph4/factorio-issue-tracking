// One sentence saying why a station is in its state, in the wording of the mock-up.
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { Line } from "../api/generated/Line";
import type { StationFloor } from "../api/generated/StationFloor";
import type { Step } from "../api/generated/Step";
import type { StorageFloor } from "../api/generated/StorageFloor";
import { LineDestinationKind } from "../api/servedList/LineDestinationKind";
import { StationState } from "../api/servedList/StationState";
import { StepRequirement } from "../api/servedList/StepRequirement";
import { WorkItemPlace } from "../api/servedList/WorkItemPlace";
import { configuredLine } from "../floor/configuredLine";
import type { FloorWorkItem } from "../api/generated/FloorWorkItem";

/** The step after another one, and the line it is on. */
interface NextStep {
  lineName: string;
  step: Step;
  sameLine: boolean;
}

/** The step after a given one: the next of its line, or the first of the line it feeds. */
export function nextStep(floorConfiguration: FloorConfiguration, { lineKey, stepLabel }: { lineKey: string; stepLabel: string }): NextStep | null {
  const line: Line | undefined = configuredLine(floorConfiguration, lineKey);
  if (!line) {
    return null;
  }
  const index: number = line.steps.findIndex((step: Step): boolean => step.label === stepLabel);
  const followingStep: Step | undefined = line.steps[index + 1];
  if (index >= 0 && followingStep) {
    return { lineName: line.name, step: followingStep, sameLine: true };
  }
  if (line.destination.kind !== LineDestinationKind.Feeds) {
    return null;
  }
  const fedLine: Line | undefined = configuredLine(floorConfiguration, line.destination.line_key);
  const firstStepOfFedLine: Step | undefined = fedLine?.steps[0];
  return fedLine && firstStepOfFedLine ? { lineName: fedLine.name, step: firstStepOfFedLine, sameLine: false } : null;
}

/** `storageFloor` is the storage before the station (its line's, for the first station), if any. */
export function stationExplanation(
  floorConfiguration: FloorConfiguration,
  { lineKey, step, stationFloor, storageFloor = null }: { lineKey: string; step: Step; stationFloor: StationFloor; storageFloor?: StorageFloor | null },
): string {
  const inWorkItemCount: number = stationFloor.floor_work_items.filter((floorWorkItem: FloorWorkItem): boolean => floorWorkItem.work_item_place === WorkItemPlace.InWork).length;
  const waitingWorkItemCount: number = stationFloor.floor_work_items.length - inWorkItemCount;
  switch (stationFloor.station_state) {
    case StationState.Bottleneck:
      return `It takes ${step.place_count} at a time and ${waitingWorkItemCount} more are waiting. Everything before it backs up.`;
    case StationState.Blocked:
      return `Work finished here has nowhere to go: ${fullStationName(nextStep(floorConfiguration, { lineKey, stepLabel: step.label }))} is full.`;
    case StationState.Starved:
      return "Nothing is coming in. Look upstream for what holds the work back.";
    case StationState.Idle: {
      const storedWorkItemCount: number = storageFloor?.work_item_count ?? 0;
      return `Nothing in work, although ${storageFloor?.name ?? "the storage"} holds ${storedWorkItemCount} not started.`;
    }
    case StationState.Running:
      return `${inWorkItemCount} of ${step.place_count} places in use, ${waitingWorkItemCount === 0 ? "nothing" : waitingWorkItemCount} waiting on the belt.`;
  }
}

/** The station a blocked one feeds, with its line when that is another one. */
function fullStationName(nextStepAfterStation: NextStep | null): string {
  if (nextStepAfterStation === null) {
    return "the next station";
  }
  if (nextStepAfterStation.sameLine) {
    return nextStepAfterStation.step.name;
  }
  return `${nextStepAfterStation.step.name} in ${nextStepAfterStation.lineName}`;
}

/** What the items counted in `work_item_count_lacking_requirement` lack, from what the step requires. */
export function lackingWords(step: Step): string {
  const requiresMergeRequest: boolean = step.requires.includes(StepRequirement.MergeRequest);
  const requiresReviewer: boolean = step.requires.includes(StepRequirement.Reviewer);
  if (requiresMergeRequest && requiresReviewer) {
    return "lack a merge request or reviewer";
  }
  return requiresMergeRequest ? "lack a merge request" : "lack a reviewer";
}
