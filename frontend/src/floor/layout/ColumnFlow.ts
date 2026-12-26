import type { FactoryFlow } from "../../api/servedList/FactoryFlow";

/** The way the lines of a factory of columns flow. */
export type ColumnFlow = Exclude<FactoryFlow, typeof FactoryFlow.Right>;
