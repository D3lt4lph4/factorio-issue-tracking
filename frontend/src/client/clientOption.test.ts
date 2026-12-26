import { describe, expect, it } from "vitest";
import { ClientChoiceKind } from "../floor/ClientChoiceKind";
import { clientChoiceOf, optionValueOf } from "./clientOption";

describe("optionValueOf", (): void => {
  it("is empty when every work item is shown", (): void => {
    expect(optionValueOf(null)).toBe("");
  });

  it("is \"any\" for the work items of any client", (): void => {
    expect(optionValueOf({ kind: ClientChoiceKind.Any })).toBe("any");
  });

  it("holds the key of the one client chosen", (): void => {
    expect(optionValueOf({ kind: ClientChoiceKind.One, key: "north" })).toBe("one:north");
  });

  it("tells a client whose key is \"any\" from any client", (): void => {
    expect(optionValueOf({ kind: ClientChoiceKind.One, key: "any" })).toBe("one:any");
  });
});

describe("clientChoiceOf", (): void => {
  it("is nothing for the empty value", (): void => {
    expect(clientChoiceOf("")).toBeNull();
  });

  it("is any client for \"any\"", (): void => {
    expect(clientChoiceOf("any")).toEqual({ kind: ClientChoiceKind.Any });
  });

  it("is the client named after \"one:\"", (): void => {
    expect(clientChoiceOf("one:north")).toEqual({ kind: ClientChoiceKind.One, key: "north" });
  });
});
