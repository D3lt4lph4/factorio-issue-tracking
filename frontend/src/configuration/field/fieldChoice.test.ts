import { expect, it } from "vitest";
import { type FieldChoice, choicesWithWritten } from "./fieldChoice";

const fieldChoices: FieldChoice[] = [
  { writtenValue: undefined, label: "Rocket" },
  { writtenValue: "train", label: "Train" },
];

it("offers only the known values when one of them is written", () => {
  expect(choicesWithWritten(fieldChoices, "train")).toEqual(fieldChoices);
});

it("shows a written value that is none of the known ones", () => {
  expect(choicesWithWritten(fieldChoices, "boat").at(-1)).toEqual({ writtenValue: "boat", label: "boat (unknown)" });
});
