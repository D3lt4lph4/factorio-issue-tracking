import { describe, expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { withRenamedLine } from "./renamedLine";

describe("renaming the key of a line", (): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = withRenamedLine(twoFactoryConfiguration(), { earlierKey: "development", newKey: "dev" });

  it("keeps its place in the order", (): void => {
    expect(Object.keys(writtenFloorConfiguration.lines)).toEqual(["bugs", "support", "dev"]);
  });

  it("keeps the lines feeding it", (): void => {
    expect(writtenFloorConfiguration.lines.bugs!.feeds).toBe("dev");
  });

  it("keeps the checks that apply to it", (): void => {
    expect(writtenFloorConfiguration.checks[0]!.applies_to).toBe("dev");
  });
});
