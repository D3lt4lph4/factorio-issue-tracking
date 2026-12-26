import { describe, expect, it } from "vitest";
import { WorkItemWarningKind } from "../api/servedList/WorkItemWarningKind";
import { warningWords } from "./warningWords";

describe("warningWords", () => {
  it("names the repository lacking a reviewer", () => {
    expect(warningWords({ kind: WorkItemWarningKind.NoReviewer, repository: "group/api" })).toBe("No reviewer on group/api");
  });
});
