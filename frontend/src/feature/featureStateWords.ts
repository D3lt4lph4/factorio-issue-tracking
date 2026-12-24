import type { FeatureProgress } from "../api/generated/FeatureProgress";

/** The state a feature card shows. `stuckStepName` is the name of the step the feature is stuck in; null when it is not stuck. */
export function featureStateWords(featureProgress: FeatureProgress, stuckStepName: string | null): string {
  if (stuckStepName !== null) {
    return `Stuck in ${stuckStepName}`;
  }
  if (featureProgress.released_work_item_count + featureProgress.open_work_item_count === 0) {
    return "No work item";
  }
  if (featureProgress.open_work_item_count > 0 && featureProgress.open_work_item_count === featureProgress.not_started_work_item_count) {
    return "Not started";
  }
  return "Moving";
}
