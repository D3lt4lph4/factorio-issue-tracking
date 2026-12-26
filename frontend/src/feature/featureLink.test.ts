import { describe, expect, it } from "vitest";
import { featureLink } from "./featureLink";

describe("featureLink", (): void => {
  it("is the address of the feature in GitLab", (): void => {
    expect(featureLink("https://gitlab.example.com/groups/example-group/-/epics/3")).toBe(
      "https://gitlab.example.com/groups/example-group/-/epics/3",
    );
  });

  it("is nothing for a feature without an address", (): void => {
    expect(featureLink(null)).toBeNull();
  });

  it("is nothing for a path lacking its host", (): void => {
    expect(featureLink("/groups/example-group/-/epics/3")).toBeNull();
  });
});
