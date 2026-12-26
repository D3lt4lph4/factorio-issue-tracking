import type { FactoryFlow as ServedFactoryFlow } from "../generated/FactoryFlow";
import type { NamedMembers } from "../../namedMembers";

/** Which way the lines of a factory run: right for a factory of rows, down or up for a factory of columns. */
export type FactoryFlow = ServedFactoryFlow;
export const FactoryFlow: NamedMembers<FactoryFlow> = {
  Right: "right",
  Down: "down",
  Up: "up",
};
