import { expect, it } from "vitest";
import { withMovedPart } from "./movedPart";

const stepNames: string[] = ["Doing", "Review", "Test"];

it("moves a thing down to the position of the next", (): void => {
  expect(withMovedPart(stepNames, { movedIndex: 0, takenIndex: 1 })).toEqual(["Review", "Doing", "Test"]);
});

it("moves a thing up to the position of the one before", (): void => {
  expect(withMovedPart(stepNames, { movedIndex: 2, takenIndex: 1 })).toEqual(["Doing", "Test", "Review"]);
});
