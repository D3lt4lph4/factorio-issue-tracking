import { describe, expect, it } from "vitest";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import { featureStateWords } from "./featureStateWords";

function featureProgress(counts: { released: number; open: number; not_started: number }): FeatureProgress {
  return { feature_id: 7, title: "Billing", web_url: null, stuck: null, ...counts };
}

describe("featureStateWords", () => {
  it("names the step a feature is stuck in", () => {
    expect(featureStateWords(featureProgress({ released: 1, open: 3, not_started: 1 }), "Review")).toBe("Stuck in Review");
  });

  it("says that a feature has no work item", () => {
    expect(featureStateWords(featureProgress({ released: 0, open: 0, not_started: 0 }), null)).toBe("No work item");
  });

  it("says that no open work item of a feature is started", () => {
    expect(featureStateWords(featureProgress({ released: 2, open: 3, not_started: 3 }), null)).toBe("Not started");
  });

  it("says that a feature moves when one of its open work items is started", () => {
    expect(featureStateWords(featureProgress({ released: 0, open: 3, not_started: 2 }), null)).toBe("Moving");
  });

  it("says that a feature moves when all its work items are released", () => {
    expect(featureStateWords(featureProgress({ released: 3, open: 0, not_started: 0 }), null)).toBe("Moving");
  });
});
