import { describe, expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { renameMainLabel } from "./renamedMainLabel";

function renamedDevelopmentMainLabel(newMainLabel: string, writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration()): WrittenFloorConfiguration {
  renameMainLabel(writtenFloorConfiguration, { writtenLine: writtenFloorConfiguration.lines.development!, newMainLabel });
  return writtenFloorConfiguration;
}

describe("renaming the main label of a line", (): void => {
  it("gives the line its new main label", (): void => {
    expect(renamedDevelopmentMainLabel("cat::build").lines.development!.main_label).toBe("cat::build");
  });

  it("keeps its position in the priority list", (): void => {
    expect(renamedDevelopmentMainLabel("cat::build").main_label_priority).toEqual(["kind::bug", "cat::build"]);
  });

  it("leaves the priority list to another line that still has the earlier one", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.lines.support!.main_label = "cat::dev";
    expect(renamedDevelopmentMainLabel("cat::build", writtenFloorConfiguration).main_label_priority).toEqual(["kind::bug", "cat::dev"]);
  });

  it("lists a main label once when the new one was already listed", (): void => {
    expect(renamedDevelopmentMainLabel("kind::bug").main_label_priority).toEqual(["kind::bug"]);
  });

  it("leaves the priority list as it was when the field is emptied", (): void => {
    expect(renamedDevelopmentMainLabel("").main_label_priority).toEqual(["kind::bug", "cat::dev"]);
  });

  it("writes no main label when the field is emptied", (): void => {
    expect(renamedDevelopmentMainLabel("").lines.development!.main_label).toBeUndefined();
  });
});
