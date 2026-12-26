import type { NamedMembers } from "../../../namedMembers";

/** Whether the lines of a factory are rows, one under the other, or columns, side by side. */
export type FactoryKind = "rows" | "columns";
export const FactoryKind: NamedMembers<FactoryKind> = {
  Rows: "rows",
  Columns: "columns",
};
