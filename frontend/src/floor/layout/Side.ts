import type { NamedMembers } from "../../namedMembers";

/** A side of a thing standing on the floor, as on a map: north is the top. */
export type Side = "north" | "south" | "west" | "east";
export const Side: NamedMembers<Side> = {
  North: "north",
  South: "south",
  West: "west",
  East: "east",
};
