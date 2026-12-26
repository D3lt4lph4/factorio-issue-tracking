import { expect, it } from "vitest";
import { KeyPrefix } from "./KeyPrefix";
import { withMovedKey } from "./movedKey";
import { withRenamedKey } from "./renamedKey";
import { unusedKey } from "./unusedKey";

const nameByKey: Record<string, string> = { bugs: "Client bugs", support: "Support", development: "Development" };

it("keeps the position of a renamed key", (): void => {
  expect(Object.keys(withRenamedKey(nameByKey, { earlierKey: "support", newKey: "help" }))).toEqual(["bugs", "help", "development"]);
});

it("moves a key down past its neighbour and those between", (): void => {
  expect(Object.keys(withMovedKey(nameByKey, { movedKey: "bugs", neighbourKey: "development" }))).toEqual(["support", "development", "bugs"]);
});

it("moves a key up past its neighbour and those between", (): void => {
  expect(Object.keys(withMovedKey(nameByKey, { movedKey: "development", neighbourKey: "bugs" }))).toEqual(["development", "bugs", "support"]);
});

it("gives a new line the first number not taken", (): void => {
  expect(unusedKey(KeyPrefix.Line, ["line-1", "line-3"])).toBe("line-2");
});
