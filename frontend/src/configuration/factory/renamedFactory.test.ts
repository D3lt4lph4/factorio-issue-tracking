import { describe, expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { factoryLines, type KeyedLine } from "./factoryLines";
import { withRenamedFactory } from "./renamedFactory";

describe("renaming a factory", () => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = withRenamedFactory(twoFactoryConfiguration(), { factoryIndex: 0, newName: "Workshop" });

  it("keeps its lines in it", () => {
    expect(factoryLines(writtenFloorConfiguration, "Workshop").map(({ lineKey }: KeyedLine) => lineKey)).toEqual(["bugs", "development"]);
  });

  it("keeps the ore in it", () => {
    expect(writtenFloorConfiguration.ore).toEqual({ factory: "Workshop" });
  });

  it("leaves the lines of the other factory where they are", () => {
    expect(writtenFloorConfiguration.lines.support!.factory).toBe("Clients");
  });
});
