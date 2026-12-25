import { describe, expect, it } from "vitest";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { withRenamedLine } from "./renamedLine";

describe("renaming the key of a line", () => {
  const writtenFloorConfiguration = withRenamedLine(twoFactoryConfiguration(), { earlierKey: "development", newKey: "dev" });

  it("keeps its place in the order", () => {
    expect(Object.keys(writtenFloorConfiguration.lines)).toEqual(["bugs", "support", "dev"]);
  });

  it("keeps the lines feeding it", () => {
    expect(writtenFloorConfiguration.lines.bugs!.feeds).toBe("dev");
  });

  it("keeps the checks that apply to it", () => {
    expect(writtenFloorConfiguration.checks[0]!.applies_to).toBe("dev");
  });
});
