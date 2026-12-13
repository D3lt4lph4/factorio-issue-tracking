// The station selected on the floor, and the work item highlighted in it when the tap was on an item; null when nothing is selected.
import { ref } from "vue";

export interface StationSelection {
  lineKey: string;
  stepLabel: string;
  /** The tapped work item, highlighted in the station panel. */
  workItemId: number | null;
}

export const selectedStation = ref<StationSelection | null>(null);
