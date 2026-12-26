// The clients chosen in the filter: any client, one client, or null for every work item.
import { type Ref, ref } from "vue";
import type { ClientChoice } from "../floor/dimming";

export const selectedClient: Ref<ClientChoice | null> = ref(null);
