import type { NamedMembers } from "../../../namedMembers";

/** The way a line runs, from its storage or first belt to its silo or platform. */
export type Flow = "east" | "south" | "north";
export const Flow: NamedMembers<Flow> = {
  East: "east",
  South: "south",
  North: "north",
};
