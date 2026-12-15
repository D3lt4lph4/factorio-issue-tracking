import { describe, expect, it } from "vitest";
import { featureLink } from "./featureLink";

describe("featureLink", () => {
  it("is the address of the feature in GitLab", () => {
    expect(featureLink("https://gitlab.example.com/groups/example-group/-/epics/3")).toBe(
      "https://gitlab.example.com/groups/example-group/-/epics/3",
    );
  });

  it("is nothing for a feature without an address or with a path lacking its host", () => {
    expect(featureLink(null)).toBeNull();
    expect(featureLink("/groups/example-group/-/epics/3")).toBeNull();
  });
});
