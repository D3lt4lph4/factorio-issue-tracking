// The feature chosen by tapping its card, or "none" for the card of the work items belonging to no feature; null when none is.
import { type Ref, ref } from "vue";

export const selectedFeature: Ref<number | "none" | null> = ref(null);

/** Selects the feature (or the work items of no feature), or clears the selection when it is already selected. */
export function toggleFeature(featureId: number | "none"): void {
  selectedFeature.value = selectedFeature.value === featureId ? null : featureId;
}
