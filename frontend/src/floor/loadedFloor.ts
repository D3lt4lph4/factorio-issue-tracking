// The configuration and floor snapshot loaded from the back end, the floor laid out from them, and the error when any of this failed.
import { ref, shallowRef } from "vue";
import { fetchFactory } from "../api/factory";
import { fetchFloor } from "../api/floor";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { errorMessage } from "../errorMessage";
import { type FloorLayout, layoutFloor } from "./layout/floorLayout";

export const loadedFactory = ref<Factory | null>(null);
export const loadedFloorSnapshot = ref<FloorSnapshot | null>(null);
/** The layout of the loaded floor snapshot; always replaced together with it. */
export const loadedFloorLayout = shallowRef<FloorLayout | null>(null);
export const loadError = ref<string | null>(null);

/** Loads both and lays the floor out; on failure keeps what was shown before and sets the error. */
export async function loadFloor(): Promise<void> {
  try {
    const [factory, floorSnapshot] = await Promise.all([fetchFactory(), fetchFloor()]);
    const floorLayout = layoutFloor(factory, floorSnapshot);
    loadedFactory.value = factory;
    loadedFloorSnapshot.value = floorSnapshot;
    loadedFloorLayout.value = floorLayout;
    loadError.value = null;
  } catch (error) {
    console.error("Loading the configuration and the floor snapshot, and laying out the floor, failed:", error);
    loadError.value = errorMessage(error);
  }
}

/** Loads the snapshot again, keeps the configuration and lays the floor out; on failure keeps what was shown before and sets the error. */
export async function reloadFloorSnapshot(): Promise<void> {
  try {
    if (!loadedFactory.value) {
      throw new Error("the floor snapshot cannot be reloaded before the configuration is loaded");
    }
    const floorSnapshot = await fetchFloor();
    const floorLayout = layoutFloor(loadedFactory.value, floorSnapshot);
    loadedFloorSnapshot.value = floorSnapshot;
    loadedFloorLayout.value = floorLayout;
    loadError.value = null;
  } catch (error) {
    console.error("Reloading the floor snapshot and laying out the floor failed:", error);
    loadError.value = errorMessage(error);
  }
}
