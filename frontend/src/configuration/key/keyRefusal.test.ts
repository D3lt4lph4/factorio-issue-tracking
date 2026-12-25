import { describe, expect, it } from "vitest";
import { factoryNameRefusal, keyRefusal } from "./keyRefusal";

describe("a typed key", () => {
  it("is taken when no other thing has it", () => {
    expect(keyRefusal("line-10", ["bugs"])).toBeNull();
  });

  it("is refused when it is a whole number", () => {
    expect(keyRefusal("10", [])).toContain("whole number");
  });

  it("is refused when another thing has it", () => {
    expect(keyRefusal("bugs", ["bugs"])).toContain("already taken");
  });

  it("is refused when it is empty", () => {
    expect(keyRefusal("", [])).toContain("empty");
  });
});

describe("the typed name of a factory", () => {
  it("is refused when it differs from another only by capitals", () => {
    expect(factoryNameRefusal("main", ["Main"])).toContain("already named");
  });

  it("may be a whole number, since factories are a list", () => {
    expect(factoryNameRefusal("10", ["Main"])).toBeNull();
  });
});
