// Which factories the floor has and which lines each one holds: those of the configuration. Everything else is given the factories formed
// here and tells them apart by their key.
import type { ColumnFlow } from "../../../api/generated/ColumnFlow";
import type { Factory } from "../../../api/generated/Factory";
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { Zone } from "../../../api/generated/Zone";
import type { LineNode } from "../lineTree";
import type { LineWithFloor } from "../lineWithFloor";
import { compareRowThenColumn } from "../zone/zoneOrder";

/** A factory none of whose lines ships by train: they flow east, one under the other. */
export interface FormedRowFactory {
  kind: "rows";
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

/** A factory whose lines all ship by train and flow the same way: they stand side by side as columns. */
export interface FormedColumnFactory {
  kind: "columns";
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
  return [...floorConfiguration.factories].sort(({ zone }, { zone: otherZone }) => compareRowThenColumn(zone, otherZone)).map((factory) => formFactory(factory, floorConfiguration, lineNodes));
}

function formFactory({ name, zone }: Factory, { lines, ore_factory_name }: FloorConfiguration, lineNodes: LineNode[]): FormedFactory {
  const lineKeys = lines.filter((line) => line.factory_name === name).map((line) => line.key);
  // A line feeds only a line of its own factory, so a line ending the flow has all its feeders with it.
  const lineNodesOfFactory = lineNodes.filter(({ lineWithFloor }) => lineWithFloor.line.factory_name === name);
  const columnLinesWithFloor = lineNodesOfFactory.map(({ lineWithFloor }) => lineWithFloor).filter(({ line }) => line.ships_by === "train");
  const firstColumnLineWithFloor = columnLinesWithFloor[0];
  if (!firstColumnLineWithFloor) {
    return { kind: "rows", factoryKey: name, zone, lineKeys, lineNodes: lineNodesOfFactory, holdsOre: ore_factory_name === name };
  }
  // The back end refuses a factory mixing lines that ship by train with others, or columns flowing both ways.
  return { kind: "columns", factoryKey: name, zone, lineKeys, columnFlow: firstColumnLineWithFloor.line.flows, columnLinesWithFloor };
}
