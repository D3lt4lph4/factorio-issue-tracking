// Which factories the floor has and which lines each one holds: those of the configuration. Everything else is given the factories formed
// here and tells them apart by their key.
import type { Factory } from "../../../api/generated/Factory";
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { Zone } from "../../../api/generated/Zone";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import type { ColumnFlow } from "../ColumnFlow";
import type { LineNode } from "../lineTree";
import type { LineWithFloor } from "../lineWithFloor";
import { compareRowThenColumn } from "../zone/zoneOrder";
import { FactoryKind } from "./FactoryKind";
import type { Line } from "../../../api/generated/Line";

/** A factory of rows: its lines flow to the right, one under the other. */
export interface FormedRowFactory {
  kind: typeof FactoryKind.Rows;
  /** The configured name of the factory. */
  factoryKey: string;
  zone: Zone;
  /** Of every line of the factory, feeders included, in the order of the configuration. */
  lineKeys: string[];
  /** The lines ending the flow, each with its feeders, in the order of the configuration. */
  lineNodes: LineNode[];
  /** The open work items on no line lie here as ore. */
  holdsOre: boolean;
}

/** A factory of columns: its lines flow down or up, side by side. */
export interface FormedColumnFactory {
  kind: typeof FactoryKind.Columns;
  /** The configured name of the factory. */
  factoryKey: string;
  zone: Zone;
  lineKeys: string[];
  columnFlow: ColumnFlow;
  /** In the order of the configuration. */
  columnLinesWithFloor: LineWithFloor[];
}

export type FormedFactory = FormedRowFactory | FormedColumnFactory;

/** The configured factories, each with the lines that name it, from the top zone row to the bottom one and in a zone row from left to right. */
export function formFactories(floorConfiguration: FloorConfiguration, lineNodes: LineNode[]): FormedFactory[] {
  return [...floorConfiguration.factories].sort(({ zone }: Factory, { zone: otherZone }: Factory): number => compareRowThenColumn(zone, otherZone)).map((factory: Factory): FormedFactory => formFactory(factory, floorConfiguration, lineNodes));
}

function formFactory({ name, zone, flows }: Factory, { lines, ore_factory_name }: FloorConfiguration, lineNodes: LineNode[]): FormedFactory {
  const lineKeys: string[] = lines.filter((line: Line): boolean => line.factory_name === name).map((line: Line): string => line.key);
  // A line feeds only a line of its own factory, so a line ending the flow has all its feeders with it.
  const lineNodesOfFactory: LineNode[] = lineNodes.filter(({ lineWithFloor }: LineNode): boolean => lineWithFloor.line.factory_name === name);
  if (flows === FactoryFlow.Right) {
    return { kind: FactoryKind.Rows, factoryKey: name, zone, lineKeys, lineNodes: lineNodesOfFactory, holdsOre: ore_factory_name === name };
  }
  // The back end refuses a line feeding a column, so every line is one ending the flow.
  const columnLinesWithFloor: LineWithFloor[] = lineNodesOfFactory.map(({ lineWithFloor }: LineNode): LineWithFloor => lineWithFloor);
  return { kind: FactoryKind.Columns, factoryKey: name, zone, lineKeys, columnFlow: flows, columnLinesWithFloor };
}
