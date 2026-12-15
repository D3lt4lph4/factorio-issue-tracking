import { describe, expect, it } from "vitest";
import { warningWords } from "./warningWords";

describe("warningWords", () => {
  it("names the repository lacking a reviewer", () => {
    expect(warningWords({ kind: "no_reviewer", repository: "group/api" })).toBe("No reviewer on group/api");
  });
});
