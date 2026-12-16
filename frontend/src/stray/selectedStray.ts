// The work items off the belts selected on the floor: the ones spilled beside a line or set aside in its parked tank (named by the line),
// or an ore patch (named by its name); null when none is. Nothing else is selected together with it.
import { ref } from "vue";

export type StraySelection = { kind: "spill"; lineKey: string } | { kind: "parked"; lineKey: string } | { kind: "ore"; name: string };

export const selectedStray = ref<StraySelection | null>(null);
