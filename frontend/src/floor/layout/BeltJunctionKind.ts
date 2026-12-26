import type { NamedMembers } from "../../namedMembers";

/** How the row of a feeder turns onto the collecting belt: by a corner for the outermost feeders, by a side inlet (tee) for those in between. */
export type BeltJunctionKind = "corner" | "tee";
export const BeltJunctionKind: NamedMembers<BeltJunctionKind> = {
  Corner: "corner",
  Tee: "tee",
};
