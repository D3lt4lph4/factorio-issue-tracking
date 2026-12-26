import { describe, expect, it } from "vitest";
import { errorMessage } from "./errorMessage";

describe("errorMessage", (): void => {
  it("is the message of an error", (): void => {
    expect(errorMessage(new Error("GitLab is not configured"))).toBe("GitLab is not configured");
  });

  it("is the thrown value written as text when it is not an error", (): void => {
    expect(errorMessage("no WebGL")).toBe("no WebGL");
  });
});
