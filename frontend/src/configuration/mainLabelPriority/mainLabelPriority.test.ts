import { describe, expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { unlistedMainLabels, withAddedMainLabel, withoutMainLabelAt } from "./mainLabelPriority";

describe("the priority between main labels", (): void => {
  it("offers the main labels of the written lines that are not listed", (): void => {
    expect(unlistedMainLabels(twoFactoryConfiguration())).toEqual(["cat::support"]);
  });

  it("offers a main label shared by two lines once", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.main_label_priority = [];
    writtenFloorConfiguration.lines.support!.main_label = "kind::bug";
    expect(unlistedMainLabels(writtenFloorConfiguration)).toEqual(["kind::bug", "cat::dev"]);
  });

  it("offers nothing for a line without a main label", (): void => {
    const writtenFloorConfiguration: WrittenFloorConfiguration = twoFactoryConfiguration();
    writtenFloorConfiguration.lines.support!.main_label = undefined;
    expect(unlistedMainLabels(writtenFloorConfiguration)).toEqual([]);
  });

  it("adds a main label below those listed", (): void => {
    expect(withAddedMainLabel(["kind::bug", "cat::dev"], "cat::support")).toEqual(["kind::bug", "cat::dev", "cat::support"]);
  });

  it("removes the main label of one position", (): void => {
    expect(withoutMainLabelAt(["kind::bug", "cat::dev", "cat::support"], 1)).toEqual(["kind::bug", "cat::support"]);
  });
});
