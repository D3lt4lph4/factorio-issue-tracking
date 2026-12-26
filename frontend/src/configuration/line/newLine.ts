import type { WrittenLine } from "../../api/generated/WrittenLine";
import type { WrittenStep } from "../../api/generated/WrittenStep";

/** A line of the factory with one step to fill in. */
export function newLine(factoryName: string): WrittenLine {
  return { name: "New line", factory: factoryName, steps: [newStep()], exits: [], parked_tanks: [] };
}

export function newStep(): WrittenStep {
  return { name: "", label: "", place_count: 1, expected_days: 1, requires: [] };
}
