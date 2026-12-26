// One walled factory of the floor, whichever way its lines are drawn: as rows (rowFactoryLayout) or as columns (columnFactoryLayout).
import type { OrePatch } from "../../../api/generated/OrePatch";
import type { Rect } from "../geometry";
import { type MeasuredColumnFactory, measureColumnFactory } from "./columnFactoryLayout";
import type { FormedFactory } from "./factoryFormation";
import { FactoryKind } from "./FactoryKind";
import { type MeasuredRowFactory, measureRowFactory } from "./rowFactoryLayout";

/** One walled factory of the floor, standing in its zone. */
export interface FactoryLayout {
  /** The configured name of the factory, which tells it from the others of the floor. */
  factoryKey: string;
  /** Shown above its wall and on its "Go to" button. */
  name: string;
  /** The ground inside its wall. */
  rect: Rect;
  lineKeys: string[];
}

/** A factory with the ground it needs, before it is known where it stands. */
export type MeasuredFactory = MeasuredRowFactory | MeasuredColumnFactory;

export function measureFactory(formedFactory: FormedFactory, { orePatches, trackCount }: { orePatches: OrePatch[]; trackCount: number }): MeasuredFactory {
  if (formedFactory.kind === FactoryKind.Columns) {
    return measureColumnFactory(formedFactory, trackCount);
  }
  return measureRowFactory(formedFactory, { orePatches, trackCount });
}
