import type { FeatureSource } from "../generated/FeatureSource";
import type { NamedMembers } from "../../namedMembers";

/** How the work items of one feature are found in GitLab. */
export type FeatureSourceKind = FeatureSource["kind"];
export const FeatureSourceKind: NamedMembers<FeatureSourceKind> = {
  Epic: "epic",
  LabelPrefix: "label_prefix",
  Parent: "parent",
};
