import type { NamedMembers } from "../namedMembers";

/** Which feature the filter keeps: none, for the work items belonging to no feature, or one of them. */
export type FeatureChoiceKind = "none" | "one";
export const FeatureChoiceKind: NamedMembers<FeatureChoiceKind> = {
  None: "none",
  One: "one",
};
