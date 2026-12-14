// The stray work items selected on the floor: the ones spilled beside a line (named by the line) or an ore patch (named by its name);
// null when none is. A stray is an open work item on no line. Nothing else is selected together with it.
import { ref } from "vue";

export type StraySelection = { kind: "spill"; lineKey: string } | { kind: "ore"; name: string };

export const selectedStray = ref<StraySelection | null>(null);
