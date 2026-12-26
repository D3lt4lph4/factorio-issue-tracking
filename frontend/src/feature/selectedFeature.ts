// The feature chosen by tapping its card, or `NO_FEATURE` for the card of the work items belonging to no feature; null when none is.
import { type Ref, ref } from "vue";
import type { NO_FEATURE } from "./noFeature";

export const selectedFeature: Ref<number | typeof NO_FEATURE | null> = ref(null);

/** Selects the feature (or the work items of no feature), or clears the selection when it is already selected. */
export function toggleFeature(featureId: number | typeof NO_FEATURE): void {
  selectedFeature.value = selectedFeature.value === featureId ? null : featureId;
}
