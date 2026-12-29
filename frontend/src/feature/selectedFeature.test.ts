import { beforeEach, describe, expect, it } from "vitest";
import type { FeatureChoice } from "../floor/dimming";
import { FeatureChoiceKind } from "../floor/FeatureChoiceKind";
import { isSelectedFeature, selectedFeature, toggleFeature } from "./selectedFeature";

const billingChoice: FeatureChoice = { kind: FeatureChoiceKind.One, featureId: "feature::Billing" };
const portalChoice: FeatureChoice = { kind: FeatureChoiceKind.One, featureId: "feature::Portal" };

beforeEach((): void => {
  selectedFeature.value = null;
});

describe("toggleFeature", (): void => {
  it("chooses the feature of the tapped card", (): void => {
    toggleFeature(billingChoice);
    expect(isSelectedFeature(billingChoice)).toBe(true);
    expect(isSelectedFeature(portalChoice)).toBe(false);
  });

  it("clears the choice when the chosen card is tapped again", (): void => {
    toggleFeature(billingChoice);
    toggleFeature({ ...billingChoice });
    expect(selectedFeature.value).toBeNull();
  });

  it("moves the choice to another tapped card", (): void => {
    toggleFeature(billingChoice);
    toggleFeature(portalChoice);
    expect(isSelectedFeature(portalChoice)).toBe(true);
  });

  it("does not take a feature named none for the card of no feature", (): void => {
    toggleFeature({ kind: FeatureChoiceKind.One, featureId: "none" });
    expect(isSelectedFeature({ kind: FeatureChoiceKind.None })).toBe(false);
  });
});
