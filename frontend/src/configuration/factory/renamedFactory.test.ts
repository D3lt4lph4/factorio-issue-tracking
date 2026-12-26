import { describe, expect, it } from "vitest";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { factoryLines, type KeyedLine } from "./factoryLines";
import { withRenamedFactory } from "./renamedFactory";

describe("renaming a factory", (): void => {
  const writtenFloorConfiguration: WrittenFloorConfiguration = withRenamedFactory(twoFactoryConfiguration(), { factoryIndex: 0, newName: "Workshop" });

  it("keeps its lines in it", (): void => {
    expect(factoryLines(writtenFloorConfiguration, "Workshop").map(({ lineKey }: KeyedLine): string => lineKey)).toEqual(["bugs", "development"]);
  });

  it("keeps the ore in it", (): void => {
    expect(writtenFloorConfiguration.ore).toEqual({ factory: "Workshop" });
  });

  it("leaves the lines of the other factory where they are", (): void => {
    expect(writtenFloorConfiguration.lines.support!.factory).toBe("Clients");
  });
});
