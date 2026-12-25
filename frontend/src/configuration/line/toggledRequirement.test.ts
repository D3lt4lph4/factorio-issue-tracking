import { expect, it } from "vitest";
import { withToggledRequirement } from "./toggledRequirement";

it("adds a requirement the step did not have", () => {
  expect(withToggledRequirement(["reviewer"], "merge_request")).toEqual(["reviewer", "merge_request"]);
});

it("takes out a requirement the step had", () => {
  expect(withToggledRequirement(["merge_request", "reviewer"], "merge_request")).toEqual(["reviewer"]);
});
