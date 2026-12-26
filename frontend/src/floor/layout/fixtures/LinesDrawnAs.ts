import type { NamedMembers } from "../../../namedMembers";

/** How the lines of a factory are drawn. */
export type LinesDrawnAs = "rows" | "columnsDown" | "columnsUp";
export const LinesDrawnAs: NamedMembers<LinesDrawnAs> = {
  Rows: "rows",
  ColumnsDown: "columnsDown",
  ColumnsUp: "columnsUp",
};
