// The work items off the belts selected on the floor: the ones spilled beside a line or set aside in one of its parked tanks (named by the line and the tank's label),
// or an ore patch (named by its name); null when none is.
import { type Ref, ref } from "vue";
import type { FloorHitKind } from "../floor/layout/FloorHitKind";

export type StraySelection = { kind: typeof FloorHitKind.Spill; lineKey: string } | { kind: typeof FloorHitKind.Parked; lineKey: string; label: string } | { kind: typeof FloorHitKind.Ore; name: string };

export const selectedStray: Ref<StraySelection | null> = ref(null);
