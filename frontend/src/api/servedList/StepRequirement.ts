import type { StepRequirement as ServedStepRequirement } from "../generated/StepRequirement";
import type { NamedMembers } from "../../namedMembers";

/** Something a work item must have to be in a step. */
export type StepRequirement = ServedStepRequirement;
export const StepRequirement: NamedMembers<StepRequirement> = {
  MergeRequest: "merge_request",
  Reviewer: "reviewer",
};
