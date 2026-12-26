import { describe, expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { withRenamedClient } from "./renamedClient";

describe("renaming the key of a client", () => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = withRenamedClient(twoFactoryConfiguration(), { earlierKey: "north", newKey: "nordic" });

  it("keeps its place in the order", () => {
    expect(Object.keys(writtenFloorConfiguration.clients)).toEqual(["nordic", "south"]);
  });

  it("keeps the lines that are only for it", () => {
    expect(writtenFloorConfiguration.lines.support!.only).toEqual({ client: "nordic", no_other_category: false });
  });
});
