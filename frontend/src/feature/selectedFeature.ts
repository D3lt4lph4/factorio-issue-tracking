// The feature chosen by tapping its card, or the choice of no feature for the card of the work items belonging to none; null when no card is chosen.
import { type Ref, ref } from "vue";
import type { FeatureChoice } from "../floor/dimming";
import { FeatureChoiceKind } from "../floor/FeatureChoiceKind";

export const selectedFeature: Ref<FeatureChoice | null> = ref(null);

/** Whether the card of this choice is the chosen one. */
export function isSelectedFeature(featureChoice: FeatureChoice): boolean {
  const selectedChoice: FeatureChoice | null = selectedFeature.value;
  if (selectedChoice === null) {
    return false;
  }
  if (selectedChoice.kind === FeatureChoiceKind.One && featureChoice.kind === FeatureChoiceKind.One) {
    return selectedChoice.featureId === featureChoice.featureId;
  }
  return selectedChoice.kind === featureChoice.kind;
}

/** Selects the feature (or the work items of no feature), or clears the selection when it is already selected. */
export function toggleFeature(featureChoice: FeatureChoice): void {
  selectedFeature.value = isSelectedFeature(featureChoice) ? null : featureChoice;
}
