// The configuration and floor snapshot loaded from the back end, the floor laid out from them, and the error when any of this failed.
import { type Ref, type ShallowRef, ref, shallowRef } from "vue";
import { FailedAnswerError } from "../api/askBackEnd";
import { fetchFloorConfiguration } from "../api/floorConfiguration";
import { fetchFloor } from "../api/floor";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { errorMessage } from "../errorMessage";
import { type FloorLayout, layoutFloor } from "./layout/floorLayout";

/** The back end answers this while the configuration in force no longer passes its checks. */
const FAULTY_CONFIGURATION_STATUS: number = 503;

export const loadedFloorConfiguration: Ref<FloorConfiguration | null> = ref(null);
export const loadedFloorSnapshot: Ref<FloorSnapshot | null> = ref(null);
/** The layout of the loaded floor snapshot; always replaced together with it. */
export const loadedFloorLayout: ShallowRef<FloorLayout | null> = shallowRef(null);
export const loadError: Ref<string | null> = ref(null);
/** The last loading failed because of the configuration: there is no floor until it is repaired. */
export const configurationIsFaulty: Ref<boolean> = ref(false);

/** Loads both and lays the floor out; on failure keeps what was shown before and sets the error. */
export async function loadFloor(): Promise<void> {
  try {
    const [floorConfiguration, floorSnapshot]: [FloorConfiguration, FloorSnapshot] = await Promise.all([fetchFloorConfiguration(), fetchFloor()]);
    const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);
    loadedFloorConfiguration.value = floorConfiguration;
    loadedFloorSnapshot.value = floorSnapshot;
    loadedFloorLayout.value = floorLayout;
    loadError.value = null;
    configurationIsFaulty.value = false;
  } catch (error) {
    console.error("Loading the configuration and the floor snapshot, and laying out the floor, failed:", error);
    loadError.value = errorMessage(error);
    configurationIsFaulty.value = error instanceof FailedAnswerError && error.status === FAULTY_CONFIGURATION_STATUS;
  }
}

/** Loads the snapshot again, keeps the configuration and lays the floor out; on failure keeps what was shown before and sets the error. */
export async function reloadFloorSnapshot(): Promise<void> {
  try {
    if (!loadedFloorConfiguration.value) {
      throw new Error("the floor snapshot cannot be reloaded before the configuration is loaded");
    }
    const floorSnapshot: FloorSnapshot = await fetchFloor();
    const floorLayout: FloorLayout = layoutFloor(loadedFloorConfiguration.value, floorSnapshot);
    loadedFloorSnapshot.value = floorSnapshot;
    loadedFloorLayout.value = floorLayout;
    loadError.value = null;
  } catch (error) {
    console.error("Reloading the floor snapshot and laying out the floor failed:", error);
    loadError.value = errorMessage(error);
  }
}
