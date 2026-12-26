import { beforeEach, expect, it } from "vitest";
import { clearRefusedKeyFromField, leaveRefusedKeyInFieldWithMessage, refusedKeyLeftInField, refusedKeysLeftInFields, type RefusedKey } from "./refusedKeysLeftInFields";

const fieldPlace: string[] = ["lines", "bugs", "key"];

beforeEach((): void => {
  refusedKeysLeftInFields.value = [];
});

it("leaves only the last key refused in a field", (): void => {
  leaveRefusedKeyInFieldWithMessage({ typedKey: "10", placedFault: { message: "whole number", place: fieldPlace } });
  leaveRefusedKeyInFieldWithMessage({ typedKey: "", placedFault: { message: "empty", place: fieldPlace } });
  expect(refusedKeysLeftInFields.value.map(({ typedKey }: RefusedKey): string => typedKey)).toEqual([""]);
});

it("clears the refused key from a field that accepted another", (): void => {
  leaveRefusedKeyInFieldWithMessage({ typedKey: "10", placedFault: { message: "whole number", place: fieldPlace } });
  clearRefusedKeyFromField(fieldPlace);
  expect(refusedKeyLeftInField(fieldPlace)).toBeUndefined();
});
