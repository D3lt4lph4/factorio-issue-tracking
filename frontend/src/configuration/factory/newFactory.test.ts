import { expect, it } from "vitest";
import { newFactory } from "./newFactory";

it("puts a new factory in the first free zone", (): void => {
  expect(newFactory([{ name: "Main", zone: "A1" }, { name: "Clients", zone: "C1" }]).zone).toBe("B1");
});

it("gives a new factory a name no other has", (): void => {
  expect(newFactory([{ name: "factory 2", zone: "A1" }]).name).toBe("Factory 3");
});
