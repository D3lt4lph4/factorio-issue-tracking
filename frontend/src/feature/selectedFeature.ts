// The feature chosen by tapping its card; null when none is.
import { ref } from "vue";

export const selectedFeature = ref<number | null>(null);

/** Selects the feature, or clears the selection when it is already selected. */
export function toggleFeature(featureId: number): void {
  selectedFeature.value = selectedFeature.value === featureId ? null : featureId;
}
