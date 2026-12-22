// The feature chosen by tapping its card, or "none" for the card of the work items belonging to no feature; null when none is.
import { ref } from "vue";

export const selectedFeature = ref<number | "none" | null>(null);

/** Selects the feature (or the work items of no feature), or clears the selection when it is already selected. */
export function toggleFeature(featureId: number | "none"): void {
  selectedFeature.value = selectedFeature.value === featureId ? null : featureId;
}
