import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import { everyPartFloor } from "../fixtures/everyPartFloor";
import { factoriesInZones } from "../fixtures/factoriesInZones";
import type { FloorConfigurationWithSnapshot } from "../fixtures/madeUpFloor";
import { lineTree } from "../lineTree";
import { linesWithFloor } from "../lineWithFloor";
import { type ColumnFlow, type FormedFactory, formFactories } from "./factoryFormation";

const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = everyPartFloor({ mainFactory: "withOre", columnsDown: true, columnsUp: true });

function formedFrom(formedFloorConfiguration: FloorConfiguration): FormedFactory[] {
  return formFactories(formedFloorConfiguration, lineTree(linesWithFloor(formedFloorConfiguration, floorSnapshot)));
}

describe("formFactories", () => {
  it("forms one factory per configured factory, under its name", () => {
    expect(formedFrom(floorConfiguration).map(({ factoryKey }) => factoryKey)).toEqual(["Main", "From clients", "From us"]);
  });

  it("gives each factory the lines that name it, in the order of the configuration", () => {
    for (const { factoryKey, lineKeys } of formedFrom(floorConfiguration)) {
      expect(lineKeys).toEqual(floorConfiguration.lines.filter((line) => line.factory_name === factoryKey).map((line) => line.key));
    }
  });

  it("draws the lines of a factory as columns when it flows down or up, as rows otherwise", () => {
    expect(formedFrom(floorConfiguration).map(({ kind }) => kind)).toEqual(["rows", "columns", "columns"]);
  });

  it("lets the columns of a factory flow the way it says", () => {
    const columnFlows: (ColumnFlow | null)[] = formedFrom(floorConfiguration).map((formedFactory) => (formedFactory.kind === "columns" ? formedFactory.columnFlow : null));
    expect(columnFlows).toEqual([null, "up", "down"]);
  });

  it("puts the ore in the factory the configuration names", () => {
    expect(formedFrom(floorConfiguration).map((formedFactory) => formedFactory.kind === "rows" && formedFactory.holdsOre)).toEqual([true, false, false]);
  });

  it("puts the ore nowhere when the configuration names no factory for it", () => {
    const [mainFormedFactory]: FormedFactory[] = formedFrom({ ...floorConfiguration, ore_factory_name: null });
    expect(mainFormedFactory).toMatchObject({ kind: "rows", holdsOre: false });
  });

  it("keeps two factories of columns flowing the same way apart", () => {
    const twoFactories: FloorConfigurationWithSnapshot = factoriesInZones([
      { zoneName: "A1", linesDrawnAs: "columnsDown" },
      { zoneName: "B1", linesDrawnAs: "columnsDown" },
    ]);
    const formedFactories: FormedFactory[] = formFactories(twoFactories.floorConfiguration, lineTree(linesWithFloor(twoFactories.floorConfiguration, twoFactories.floorSnapshot)));
    expect(formedFactories.map(({ lineKeys }) => lineKeys)).toEqual([["A1-line-0"], ["B1-line-0"]]);
  });

  it("orders the factories by zone row, then by zone column, whatever the order of the configuration", () => {
    const unorderedFactories: FloorConfigurationWithSnapshot = factoriesInZones((["B2", "C1", "A2", "A1"] as const).map((zoneName) => ({ zoneName, linesDrawnAs: "rows" })));
    const formedFactories: FormedFactory[] = formFactories(unorderedFactories.floorConfiguration, lineTree(linesWithFloor(unorderedFactories.floorConfiguration, unorderedFactories.floorSnapshot)));
    expect(formedFactories.map(({ factoryKey }) => factoryKey)).toEqual(["A1", "C1", "A2", "B2"]);
  });
});
