import { expect, it } from "vitest";
import { reactive } from "vue";
import { identityOf } from "./identityOf";

it("gives a thing the same identity seen through Vue or not", (): void => {
  const step: { name: string } = { name: "Doing" };
  expect(identityOf(reactive(step))).toBe(identityOf(step));
});

it("tells two things apart that hold the same", (): void => {
  expect(identityOf({ name: "Doing" })).not.toBe(identityOf({ name: "Doing" }));
});
