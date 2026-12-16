// The work items off the belts selected on the floor: the ones spilled beside a line or set aside in one of its parked tanks (named by the line and the tank's label),
// or an ore patch (named by its name); null when none is. Nothing else is selected together with it.
import { ref } from "vue";

export type StraySelection = { kind: "spill"; lineKey: string } | { kind: "parked"; lineKey: string; label: string } | { kind: "ore"; name: string };

export const selectedStray = ref<StraySelection | null>(null);
