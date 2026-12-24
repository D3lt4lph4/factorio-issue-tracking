// The configuration and floor snapshot loaded from the back end, and the error when loading failed.
import { ref } from "vue";
import { fetchFactory } from "../api/factory";
import { fetchFloor } from "../api/floor";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { errorMessage } from "../errorMessage";

export const loadedFactory = ref<Factory | null>(null);
export const loadedFloorSnapshot = ref<FloorSnapshot | null>(null);
export const loadError = ref<string | null>(null);

/** Loads both; on failure keeps what was shown before and sets the error. */
export async function loadFloor(): Promise<void> {
  try {
    const [factory, floorSnapshot] = await Promise.all([fetchFactory(), fetchFloor()]);
    loadedFactory.value = factory;
    loadedFloorSnapshot.value = floorSnapshot;
    loadError.value = null;
  } catch (error) {
    loadError.value = errorMessage(error);
  }
}

/** Loads the snapshot again and keeps the configuration; on failure keeps what was shown before and sets the error. */
export async function reloadFloorSnapshot(): Promise<void> {
  try {
    loadedFloorSnapshot.value = await fetchFloor();
    loadError.value = null;
  } catch (error) {
    loadError.value = errorMessage(error);
  }
}
