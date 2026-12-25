// Which factories the floor has and which lines each one holds. The only place that decides it: everything else is given the factories
// formed here, tells them apart by their key, and reads the direction of their columns only to draw them.
import type { ColumnFlow } from "../../api/generated/ColumnFlow";
import type { Line } from "../../api/generated/Line";
import type { LineNode } from "./lineTree";
import type { LineWithFloor } from "./lineWithFloor";

/** Kept for the main factory, even on a floor that does not draw it. */
export const MAIN_FACTORY_KEY = "main";
const MAIN_FACTORY_NAME = "Main";
/** Shown for a column factory whose first column names no group. */
const UNGROUPED_COLUMN_FACTORY_NAME = "By train";

/** The factory of the lines that do not ship by train. It may be left without any line. */
export interface FormedMainFactory {
  factoryKey: string;
  factoryName: string;
  /** Of every line of the factory, feeders included, in the order of the configuration. */
  lineKeys: string[];
  /** The lines ending the flow, each with its feeders, in the order of the configuration. */
  lineNodes: LineNode[];
}

/** A factory of lines shipping by train; it has at least one, and all its columns flow the same way. */
export interface FormedColumnFactory {
  factoryKey: string;
  factoryName: string;
  columnFlow: ColumnFlow;
  /** In the order of the configuration. */
  columnLinesWithFloor: LineWithFloor[];
}

/** Every factory of the floor, with the lines it holds. */
export interface FormedFactories {
  formedMainFactory: FormedMainFactory;
  /** From the top of the floor to its bottom. */
  formedColumnFactories: FormedColumnFactory[];
}

/**
 * How factories are formed today: the columns flowing up form one factory, those flowing down another, and every other line is in the
 * main one. To be replaced by the named factories of the configuration, each listing its lines.
 */
export function formFactories(configuredLines: Line[], lineNodes: LineNode[]): FormedFactories {
  const columnLinesWithFloor = lineNodes.filter(isColumn).map(({ lineWithFloor }) => lineWithFloor);
  const columnLineKeys = new Set(columnLinesWithFloor.map(({ line }) => line.key));
  const formedMainFactory: FormedMainFactory = {
    factoryKey: MAIN_FACTORY_KEY,
    factoryName: MAIN_FACTORY_NAME,
    lineKeys: configuredLines.map((line) => line.key).filter((lineKey) => !columnLineKeys.has(lineKey)),
    lineNodes: lineNodes.filter((lineNode) => !isColumn(lineNode)),
  };
  const formedColumnFactories: FormedColumnFactory[] = [];
  const takenFactoryKeys = [MAIN_FACTORY_KEY];
  // The columns flowing up come first, so that they stand above the others: the tracks are laid for that order.
  for (const columnFlow of ["up", "down"] as const) {
    const linesWithFloorOfFactory = columnLinesWithFloor.filter(({ line }) => line.flows === columnFlow);
    if (linesWithFloorOfFactory.length > 0) {
      const factoryName = linesWithFloorOfFactory[0]!.line.group ?? UNGROUPED_COLUMN_FACTORY_NAME;
      const factoryKey = freeFactoryKey(factoryName, takenFactoryKeys);
      takenFactoryKeys.push(factoryKey);
      formedColumnFactories.push({ factoryKey, factoryName, columnFlow, columnLinesWithFloor: linesWithFloorOfFactory });
    }
  }
  return { formedMainFactory, formedColumnFactories };
}

/** A line that ends and ships by train. */
function isColumn({ lineWithFloor }: LineNode): boolean {
  return lineWithFloor.line.ships_by === "train";
}

/** The name of the factory itself, followed by a number when another factory already has it: "Clients", then "Clients 2". */
function freeFactoryKey(factoryName: string, takenFactoryKeys: string[]): string {
  let factoryKey = factoryName;
  let sameNameCount = 1;
  while (takenFactoryKeys.includes(factoryKey)) {
    sameNameCount += 1;
    factoryKey = `${factoryName} ${sameNameCount}`;
  }
  return factoryKey;
}
