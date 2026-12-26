// A factory of rows: its lines one under the other, the ore on their left and, on a floor with tracks, the yard on their right.
import type { OrePatch } from "../../../api/generated/OrePatch";
import type { Zone } from "../../../api/generated/Zone";
import { BeltState } from "../../../api/servedList/BeltState";
import { type FedLineLayout, layLineNode, type MeasuredLineNode, measureLineNode, stackedHeight, widestOf } from "../feederLayout";
import { FLOOR_MARGIN, ORE_STRIP_WIDTH } from "../floorMeasures";
import type { Point, Size } from "../geometry";
import { layOrePatches, type OreLayout, orePatchesHeight } from "../oreLayout";
import { layYard, type TracksInsideFactory, yardWidth } from "../track/tracksInsideFactory";
import type { FormedRowFactory } from "./factoryFormation";
import { FactoryKind } from "./FactoryKind";

/** A factory of rows with the ground it needs. */
export interface MeasuredRowFactory {
  kind: typeof FactoryKind.Rows;
  factoryKey: string;
  zone: Zone;
  size: Size;
  tracksInsideFactory: TracksInsideFactory;
  formedRowFactory: FormedRowFactory;
  /** The lines ending the flow, each with its feeders, in the order of the configuration. */
  measuredLineNodes: MeasuredLineNode[];
  /** Empty in a factory that does not hold the ore. */
  orePatches: OrePatch[];
}

/** `trackCount` tracks run through its yard. */
export function measureRowFactory(formedRowFactory: FormedRowFactory, { orePatches, trackCount }: { orePatches: OrePatch[]; trackCount: number }): MeasuredRowFactory {
  const { factoryKey, zone, lineNodes, holdsOre }: FormedRowFactory = formedRowFactory;
  const orePatchesOfFactory: OrePatch[] = holdsOre ? orePatches : [];
  const measuredLineNodes: MeasuredLineNode[] = lineNodes.map(measureLineNode);
  const size: Size = {
    width: 2 * FLOOR_MARGIN + oreStripWidth(orePatchesOfFactory) + widestOf(measuredLineNodes) + yardWidth(trackCount),
    height: 2 * FLOOR_MARGIN + Math.max(stackedHeight(measuredLineNodes), orePatchesHeight(orePatchesOfFactory)),
  };
  return { kind: FactoryKind.Rows, factoryKey, zone, size, tracksInsideFactory: layYard(size, trackCount), formedRowFactory, measuredLineNodes, orePatches: orePatchesOfFactory };
}

/** A factory of rows laid out, with all it holds. */
export interface RowFactoryContentLayout {
  fedLineLayouts: FedLineLayout[];
  oreLayouts: OreLayout[];
}

/** The lines ending the flow stand one under the other, each with its feeders on its left; the ore lies on a strip left of them all. */
export function layRowFactory({ measuredLineNodes, orePatches }: MeasuredRowFactory, factoryTopLeftPoint: Point): RowFactoryContentLayout {
  const contentLeft: number = factoryTopLeftPoint.x + FLOOR_MARGIN;
  const contentTop: number = factoryTopLeftPoint.y + FLOOR_MARGIN;
  const linesLeft: number = contentLeft + oreStripWidth(orePatches);
  const fedLineLayouts: FedLineLayout[] = [];
  let lineNodeTop: number = contentTop;
  for (const measuredLineNode of measuredLineNodes) {
    const topLeftPoint: Point = { x: linesLeft, y: lineNodeTop };
    fedLineLayouts.push(...layLineNode({ measuredLineNode, topLeftPoint, lastBeltState: BeltState.Moving }).fedLineLayouts);
    lineNodeTop += measuredLineNode.size.height;
  }
  return { fedLineLayouts, oreLayouts: layOrePatches(orePatches, { x: contentLeft, y: contentTop }) };
}

function oreStripWidth(orePatches: OrePatch[]): number {
  return orePatches.length > 0 ? ORE_STRIP_WIDTH : 0;
}
