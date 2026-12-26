import { describe, expect, it } from "vitest";
import { NoLineReasonKind } from "../api/servedList/NoLineReasonKind";
import { noLineReasonSentence } from "./noLineReasonWords";

describe("why no line holds a work item of the ore", (): void => {
  it("says that it carries no main label", (): void => {
    expect(noLineReasonSentence({ kind: NoLineReasonKind.NoMainLabel })).toBe("Carries no main label.");
  });

  it("names the two main labels the priority list does not decide between", (): void => {
    expect(noLineReasonSentence({ kind: NoLineReasonKind.MainLabelsWithoutPriority, main_labels: ["cat::dev", "kind::bug"] })).toBe(
      "Carries the main labels cat::dev and kind::bug, and the priority list does not decide between them.",
    );
  });

  it("separates more than two main labels with commas before the last one", (): void => {
    expect(noLineReasonSentence({ kind: NoLineReasonKind.MainLabelsWithoutPriority, main_labels: ["cat::dev", "kind::bug", "cat::support"] })).toBe(
      "Carries the main labels cat::dev, kind::bug and cat::support, and the priority list does not decide between them.",
    );
  });

  it("names the main label whose lines do not take it", (): void => {
    expect(noLineReasonSentence({ kind: NoLineReasonKind.NotTakenByLinesOfMainLabel, main_label: "cat::dev" })).toBe("No line of the main label cat::dev takes it.");
  });
});
