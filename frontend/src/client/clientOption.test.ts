import { describe, expect, it } from "vitest";
import { ClientChoiceKind } from "../floor/ClientChoiceKind";
import { clientChoiceOf, optionValueOf } from "./clientOption";

describe("optionValueOf", () => {
  it("is empty when every work item is shown", () => {
    expect(optionValueOf(null)).toBe("");
  });

  it("is \"any\" for the work items of any client", () => {
    expect(optionValueOf({ kind: ClientChoiceKind.Any })).toBe("any");
  });

  it("holds the key of the one client chosen", () => {
    expect(optionValueOf({ kind: ClientChoiceKind.One, key: "north" })).toBe("one:north");
  });

  it("tells a client whose key is \"any\" from any client", () => {
    expect(optionValueOf({ kind: ClientChoiceKind.One, key: "any" })).toBe("one:any");
  });
});

describe("clientChoiceOf", () => {
  it("is nothing for the empty value", () => {
    expect(clientChoiceOf("")).toBeNull();
  });

  it("is any client for \"any\"", () => {
    expect(clientChoiceOf("any")).toEqual({ kind: ClientChoiceKind.Any });
  });

  it("is the client named after \"one:\"", () => {
    expect(clientChoiceOf("one:north")).toEqual({ kind: ClientChoiceKind.One, key: "north" });
  });
});
