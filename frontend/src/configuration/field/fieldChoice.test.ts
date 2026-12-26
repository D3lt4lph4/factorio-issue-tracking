import { expect, it } from "vitest";
import { Shipping } from "../../api/servedList/Shipping";
import { type FieldChoice, choicesWithWritten } from "./fieldChoice";

const fieldChoices: FieldChoice[] = [
  { writtenValue: undefined, label: "Rocket" },
  { writtenValue: Shipping.Train, label: "Train" },
];

it("offers only the known values when one of them is written", (): void => {
  expect(choicesWithWritten(fieldChoices, Shipping.Train)).toEqual(fieldChoices);
});

it("shows a written value that is none of the known ones", (): void => {
  expect(choicesWithWritten(fieldChoices, "boat").at(-1)).toEqual({ writtenValue: "boat", label: "boat (unknown)" });
});
