// The station selected on the floor, and the work item highlighted in it when the tap was on an item; null when nothing is selected.
import { type Ref, ref } from "vue";

export interface StationSelection {
  lineKey: string;
  stepLabel: string;
  /** The tapped work item; null when the tap was not on one. */
  workItemId: number | null;
}

export const selectedStation: Ref<StationSelection | null> = ref(null);
