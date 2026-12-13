// The configuration and floor snapshot loaded from the back end, and the error when loading failed.
import { ref } from "vue";
import { fetchFactory } from "../api/factory";
import { fetchFloor } from "../api/floor";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";

export const loadedFactory = ref<Factory | null>(null);
export const loadedSnapshot = ref<FloorSnapshot | null>(null);
export const loadError = ref<string | null>(null);

function message(caught: unknown): string {
  return caught instanceof Error ? caught.message : String(caught);
}

/** Loads both; on failure keeps what was shown before and sets the error. */
export async function loadFloor(): Promise<void> {
  try {
    const [factory, snapshot] = await Promise.all([fetchFactory(), fetchFloor()]);
    loadedFactory.value = factory;
    loadedSnapshot.value = snapshot;
    loadError.value = null;
  } catch (caught) {
    loadError.value = message(caught);
  }
}

/** After a sync: only the snapshot changes, the configuration is read once at back end start-up. */
export async function reloadSnapshot(): Promise<void> {
  try {
    loadedSnapshot.value = await fetchFloor();
    loadError.value = null;
  } catch (caught) {
    loadError.value = message(caught);
  }
}
