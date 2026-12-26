import { describe, expect, it } from "vitest";
import { factoryNameRefusal, keyRefusal } from "./keyRefusal";

describe("a typed key", (): void => {
  it("is taken when no other thing has it", (): void => {
    expect(keyRefusal("line-10", ["bugs"])).toBeNull();
  });

  it("is refused when it is a whole number", (): void => {
    expect(keyRefusal("10", [])).toContain("whole number");
  });

  it("is refused when another thing has it", (): void => {
    expect(keyRefusal("bugs", ["bugs"])).toContain("already taken");
  });

  it("is refused when it is empty", (): void => {
    expect(keyRefusal("", [])).toContain("empty");
  });
});

describe("the typed name of a factory", (): void => {
  it("is refused when it differs from another only by capitals", (): void => {
    expect(factoryNameRefusal("main", ["Main"])).toContain("already named");
  });

  it("may be a whole number, since factories are a list", (): void => {
    expect(factoryNameRefusal("10", ["Main"])).toBeNull();
  });
});
