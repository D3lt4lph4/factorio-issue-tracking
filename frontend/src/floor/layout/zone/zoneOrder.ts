// The two orders in which zones are read, for sorting: negative when `zone` comes first.
import type { Zone } from "../../../api/generated/Zone";

/** Row by row from the top, and in a row from left to right. */
export function compareRowThenColumn(zone: Zone, otherZone: Zone): number {
  return zone.row_number === otherZone.row_number ? zone.column_number - otherZone.column_number : zone.row_number - otherZone.row_number;
}

/** Column by column from the left, and in a column from top to bottom. */
export function compareColumnThenRow(zone: Zone, otherZone: Zone): number {
  return zone.column_number === otherZone.column_number ? zone.row_number - otherZone.row_number : zone.column_number - otherZone.column_number;
}
