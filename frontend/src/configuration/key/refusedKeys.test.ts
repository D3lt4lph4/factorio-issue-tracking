import { beforeEach, expect, it } from "vitest";
import { forgetRefusedKeyAt, refusedKeyAt, refusedKeys, refuseKey } from "./refusedKeys";

const place: string[] = ["lines", "bugs", "key"];

beforeEach(() => {
  refusedKeys.value = [];
});

it("keeps only the last key refused in a field", () => {
  refuseKey({ typedKey: "10", placedFault: { message: "whole number", place } });
  refuseKey({ typedKey: "", placedFault: { message: "empty", place } });
  expect(refusedKeys.value.map(({ typedKey }) => typedKey)).toEqual([""]);
});

it("forgets the refused key of a field that took another", () => {
  refuseKey({ typedKey: "10", placedFault: { message: "whole number", place } });
  forgetRefusedKeyAt(place);
  expect(refusedKeyAt(place)).toBeUndefined();
});
