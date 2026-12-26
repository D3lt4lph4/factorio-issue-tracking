import type { Shipping as ServedShipping } from "../generated/Shipping";
import type { NamedMembers } from "../../namedMembers";

/** What carries away the finished work items at the end of a line. */
export type Shipping = ServedShipping;
export const Shipping: NamedMembers<Shipping> = {
  Rocket: "rocket",
  Train: "train",
};
