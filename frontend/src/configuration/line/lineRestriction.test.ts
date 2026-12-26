import { expect, it } from "vitest";
import { changedLineRestriction } from "./lineRestriction";

it("starts a restriction with the first thing restricted", (): void => {
  expect(changedLineRestriction(undefined, { by_email: false })).toEqual({ by_email: false });
});

it("leaves the rest of the restriction as it was", (): void => {
  expect(changedLineRestriction({ client: "north" }, { by_email: true })).toEqual({ client: "north", by_email: true });
});

it("is not written any more once it restricts nothing", (): void => {
  expect(changedLineRestriction({ client: "north" }, { client: undefined })).toBeUndefined();
});

it("is still written while it restricts how the work items were created", (): void => {
  expect(changedLineRestriction({ client: "north", by_email: false }, { client: undefined })).toEqual({ by_email: false });
});
