// The lines whose fields are shown on the page of the configuration; the others show only their name and steps.
import { type Ref, ref } from "vue";

export const openedLineKeys: Ref<Set<string>> = ref(new Set<string>());

export function toggleOpenedLine(lineKey: string): void {
  if (!openedLineKeys.value.delete(lineKey)) {
    openedLineKeys.value.add(lineKey);
  }
}
