// The silo selected on the floor (by tapping it), named by its line; null when none is. A station, a storage and a silo are never selected together.
import { ref } from "vue";

export interface SiloSelection {
  lineKey: string;
}

export const selectedSilo = ref<SiloSelection | null>(null);
