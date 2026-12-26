// Two factories of columns, one flowing down and one flowing up, their columns as narrow and as close as columns stand, with long names but for one: a platform
// at the end of one group, a rocket silo and a wide machine at the end of the other, and a platform beside the wall. No column has exits, so nothing keeps a last belt long.
import type { Line } from "../../../api/generated/Line";
import type { LineFloor } from "../../../api/generated/LineFloor";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import { LineDestinationKind } from "../../../api/servedList/LineDestinationKind";
import { Shipping } from "../../../api/servedList/Shipping";
import type { ColumnFlow } from "../ColumnFlow";
import { COLUMN_FACTORIES, type FloorConfigurationWithSnapshot, madeUpFloor, type MadeUpLine } from "./madeUpFloor";

/** The same columns in both factories, so that only the way they flow tells the two apart. */
function closeColumnsFlowing(columnFlow: ColumnFlow): MadeUpLine[] {
  const narrowColumn: Omit<MadeUpLine, "key"> = { steps: [{ placeCount: 1, workItemCount: 1 }], storage: { capacity: 10, workItemCount: 2 }, column: columnFlow, loadingCount: 3 };
  const keyOf = (name: string): string => `${name}-${columnFlow}`;
  return [
    { ...narrowColumn, key: keyOf("letters"), group: "Daily work" },
    { ...narrowColumn, key: keyOf("orders"), group: "Daily work", shipsBy: Shipping.Rocket },
    { ...narrowColumn, key: keyOf("claims"), group: "Daily work" },
    { ...narrowColumn, key: keyOf("audits"), group: "Reviews", shipsBy: Shipping.Rocket },
    { ...narrowColumn, key: keyOf("refunds"), group: "Reviews", shipsBy: Shipping.Rocket, steps: [{ placeCount: 12, workItemCount: 1 }] },
    { ...narrowColumn, key: keyOf("returns") },
  ];
}

function storageNameOf(lineKey: string): string {
  return `Planned for the next quarter, ${lineKey}`;
}

export function closeColumnsFloor(): FloorConfigurationWithSnapshot {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = madeUpFloor({
    factories: [COLUMN_FACTORIES[FactoryFlow.Up], COLUMN_FACTORIES[FactoryFlow.Down]],
    madeUpLines: [...closeColumnsFlowing(FactoryFlow.Down), ...closeColumnsFlowing(FactoryFlow.Up)],
    orePatches: [],
  });
  const lines: Line[] = floorConfiguration.lines.map((line: Line): Line => ({
    ...line,
    name: `${line.key}, the requests of the operations department`,
    storage: line.storage && { ...line.storage, name: storageNameOf(line.key) },
    destination: { kind: LineDestinationKind.EndsAt, final_state: line.key.startsWith("returns") ? "done" : `answered and confirmed, ${line.key}` },
  }));
  const line_floors: LineFloor[] = floorSnapshot.line_floors.map((lineFloor: LineFloor): LineFloor => ({
    ...lineFloor,
    storage_floor: lineFloor.storage_floor && { ...lineFloor.storage_floor, name: storageNameOf(lineFloor.key) },
  }));
  return { floorConfiguration: { ...floorConfiguration, lines }, floorSnapshot: { ...floorSnapshot, line_floors } };
}
