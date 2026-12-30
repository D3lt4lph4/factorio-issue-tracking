import { describe, expect, it } from "vitest";
import type { FloorPlan } from "../../../api/generated/FloorPlan";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import type { ColumnFlow } from "../ColumnFlow";
import { everyPartFloor } from "../fixtures/everyPartFloor";
import { factoriesInZones, type MadeUpFactory } from "../fixtures/factoriesInZones";
import { KeptMainFactory } from "../fixtures/KeptMainFactory";
import { LinesDrawnAs } from "../fixtures/LinesDrawnAs";
import type { FloorPlanWithSnapshot } from "../fixtures/madeUpFloor";
import { lineTree } from "../lineTree";
import { linesWithFloor } from "../lineWithFloor";
import { type FormedFactory, formFactories } from "./factoryFormation";
import { FactoryKind } from "./FactoryKind";
import type { Line } from "../../../api/generated/Line";

const { floorPlan, floorSnapshot }: FloorPlanWithSnapshot = everyPartFloor({ mainFactory: KeptMainFactory.WithOre, columnsDown: true, columnsUp: true });

function formedFrom(formedFloorPlan: FloorPlan): FormedFactory[] {
  return formFactories(formedFloorPlan, lineTree(linesWithFloor(formedFloorPlan, floorSnapshot)));
}

describe("formFactories", (): void => {
  it("forms one factory per configured factory, under its name", (): void => {
    expect(formedFrom(floorPlan).map(({ factoryKey }: FormedFactory): string => factoryKey)).toEqual(["Main", "From clients", "From us"]);
  });

  it("gives each factory the lines that name it, in the order of the floor plan", (): void => {
    for (const { factoryKey, lineKeys } of formedFrom(floorPlan)) {
      expect(lineKeys).toEqual(floorPlan.lines.filter((line: Line): boolean => line.factory_name === factoryKey).map((line: Line): string => line.key));
    }
  });

  it("draws the lines of a factory as columns when it flows down or up, as rows otherwise", (): void => {
    expect(formedFrom(floorPlan).map(({ kind }: FormedFactory): FactoryKind => kind)).toEqual([FactoryKind.Rows, FactoryKind.Columns, FactoryKind.Columns]);
  });

  it("lets the columns of a factory flow the way it says", (): void => {
    const columnFlows: (ColumnFlow | null)[] = formedFrom(floorPlan).map((formedFactory: FormedFactory): ColumnFlow | null => (formedFactory.kind === FactoryKind.Columns ? formedFactory.columnFlow : null));
    expect(columnFlows).toEqual([null, FactoryFlow.Up, FactoryFlow.Down]);
  });

  it("puts the ore in the factory the floor plan names", (): void => {
    expect(formedFrom(floorPlan).map((formedFactory: FormedFactory): boolean => formedFactory.kind === FactoryKind.Rows && formedFactory.holdsOre)).toEqual([true, false, false]);
  });

  it("puts the ore nowhere when the floor plan names no factory for it", (): void => {
    const [mainFormedFactory]: FormedFactory[] = formedFrom({ ...floorPlan, ore_factory_name: null });
    expect(mainFormedFactory).toMatchObject({ kind: FactoryKind.Rows, holdsOre: false });
  });

  it("keeps two factories of columns flowing the same way apart", (): void => {
    const twoFactories: FloorPlanWithSnapshot = factoriesInZones([
      { zoneName: "A1", linesDrawnAs: LinesDrawnAs.ColumnsDown },
      { zoneName: "B1", linesDrawnAs: LinesDrawnAs.ColumnsDown },
    ]);
    const formedFactories: FormedFactory[] = formFactories(twoFactories.floorPlan, lineTree(linesWithFloor(twoFactories.floorPlan, twoFactories.floorSnapshot)));
    expect(formedFactories.map(({ lineKeys }: FormedFactory): string[] => lineKeys)).toEqual([["A1-line-0"], ["B1-line-0"]]);
  });

  it("orders the factories by zone row, then by zone column, whatever the order of the floor plan", (): void => {
    const unorderedFactories: FloorPlanWithSnapshot = factoriesInZones(["B2", "C1", "A2", "A1"].map((zoneName: string): MadeUpFactory => ({ zoneName, linesDrawnAs: LinesDrawnAs.Rows })));
    const formedFactories: FormedFactory[] = formFactories(unorderedFactories.floorPlan, lineTree(linesWithFloor(unorderedFactories.floorPlan, unorderedFactories.floorSnapshot)));
    expect(formedFactories.map(({ factoryKey }: FormedFactory): string => factoryKey)).toEqual(["A1", "C1", "A2", "B2"]);
  });
});
