// One sentence saying why a station is in its state, in the wording of the mock-up. No state here.
import type { Factory } from "../api/generated/Factory";
import type { StationFloor } from "../api/generated/StationFloor";
import type { Step } from "../api/generated/Step";
import type { StorageFloor } from "../api/generated/StorageFloor";

/** The step after a given one: the next of its line, or the first of the line it feeds. */
export function nextStep(factory: Factory, lineKey: string, stepLabel: string): { lineName: string; step: Step; sameLine: boolean } | null {
  const line = factory.lines.find((candidate) => candidate.key === lineKey);
  if (!line) {
    return null;
  }
  const index = line.steps.findIndex((step) => step.label === stepLabel);
  const following = line.steps[index + 1];
  if (index >= 0 && following) {
    return { lineName: line.name, step: following, sameLine: true };
  }
  if (line.destination.kind !== "feeds") {
    return null;
  }
  const fedKey = line.destination.line;
  const fed = factory.lines.find((candidate) => candidate.key === fedKey);
  const first = fed?.steps[0];
  return fed && first ? { lineName: fed.name, step: first, sameLine: false } : null;
}

/** `storage` is the storage before the station (its line's, for the first station), if any. */
export function stationExplanation(factory: Factory, lineKey: string, step: Step, station: StationFloor, storage: StorageFloor | null = null): string {
  const inWork = station.items.filter((item) => item.place === "in_work").length;
  const waiting = station.items.length - inWork;
  switch (station.state) {
    case "bottleneck":
      return `It takes ${step.places} at a time and ${waiting} more are waiting. Everything before it backs up.`;
    case "blocked": {
      const next = nextStep(factory, lineKey, step.label);
      const where = next ? (next.sameLine ? next.step.name : `${next.step.name} in ${next.lineName}`) : "the next station";
      return `Work finished here has nowhere to go: ${where} is full.`;
    }
    case "starved":
      return "Nothing is coming in. Look upstream for what holds the work back.";
    case "idle": {
      const count = storage?.count ?? 0;
      return `Nothing in work, although ${storage?.name ?? "the storage"} holds ${count} not started.`;
    }
    case "running":
      return `${inWork} of ${step.places} places in use, ${waiting === 0 ? "nothing" : waiting} waiting on the belt.`;
  }
}

/** What the items counted in `lacking_requirement` lack, from what the step requires. */
export function lackingWords(step: Step): string {
  const mergeRequest = step.requires.includes("merge_request");
  const reviewer = step.requires.includes("reviewer");
  if (mergeRequest && reviewer) {
    return "lack a merge request or reviewer";
  }
  return mergeRequest ? "lack a merge request" : "lack a reviewer";
}
