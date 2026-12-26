import type { NamedMembers } from "../../namedMembers";

/** What the view can be asked to show whole. */
export type ShownAreaKind = "opening" | "wholeFloor" | "factory";
export const ShownAreaKind: NamedMembers<ShownAreaKind> = {
  Opening: "opening",
  WholeFloor: "wholeFloor",
  Factory: "factory",
};
