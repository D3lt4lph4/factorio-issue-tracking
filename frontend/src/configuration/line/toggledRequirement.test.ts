import { expect, it } from "vitest";
import { StepRequirement } from "../../api/servedList/StepRequirement";
import { withToggledRequirement } from "./toggledRequirement";

it("adds a requirement the step did not have", (): void => {
  expect(withToggledRequirement([StepRequirement.Reviewer], StepRequirement.MergeRequest)).toEqual([StepRequirement.Reviewer, StepRequirement.MergeRequest]);
});

it("takes out a requirement the step had", (): void => {
  expect(withToggledRequirement([StepRequirement.MergeRequest, StepRequirement.Reviewer], StepRequirement.MergeRequest)).toEqual([StepRequirement.Reviewer]);
});
