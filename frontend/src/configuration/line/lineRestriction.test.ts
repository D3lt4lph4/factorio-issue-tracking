import { expect, it } from "vitest";
import { changedLineRestriction } from "./lineRestriction";

it("starts a restriction with the first thing restricted", () => {
  expect(changedLineRestriction(undefined, { by_email: false })).toEqual({ by_email: false, no_other_category: false });
});

it("leaves the rest of the restriction as it was", () => {
  expect(changedLineRestriction({ client: "north", no_other_category: false }, { no_other_category: true })).toEqual({ client: "north", no_other_category: true });
});

it("is not written any more once it restricts nothing", () => {
  expect(changedLineRestriction({ client: "north", no_other_category: false }, { client: undefined })).toBeUndefined();
});
