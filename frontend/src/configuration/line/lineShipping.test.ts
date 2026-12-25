import { expect, it } from "vitest";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { newLine } from "./newLine";
import { changeLineShipping } from "./lineShipping";

function columnLine(): WrittenLine {
  return { ...newLine("Main"), ships_by: "train", group: "From us" };
}

it("forgets the group of a line once it no longer ships by train", () => {
  const writtenLine = columnLine();
  changeLineShipping(writtenLine, undefined);
  expect(writtenLine.group).toBeUndefined();
});

it("keeps the group of a line that ships by train", () => {
  const writtenLine = columnLine();
  changeLineShipping(writtenLine, "train");
  expect(writtenLine).toEqual(columnLine());
});
