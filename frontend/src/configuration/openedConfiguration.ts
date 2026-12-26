// Whether the configuration is shown in place of the floor.
import { type Ref, ref } from "vue";
import { loadEditedConfiguration } from "./editedConfiguration";

export const configurationIsOpened: Ref<boolean> = ref(false);

export async function openConfiguration(): Promise<void> {
  configurationIsOpened.value = true;
  await loadEditedConfiguration();
}

export function closeConfiguration(): void {
  configurationIsOpened.value = false;
}
