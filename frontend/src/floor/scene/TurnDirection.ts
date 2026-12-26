import type { NamedMembers } from "../../namedMembers";

/** Which way the track turns at a corner, as seen on screen. */
export type TurnDirection = "clockwise" | "anticlockwise";
export const TurnDirection: NamedMembers<TurnDirection> = {
  Clockwise: "clockwise",
  Anticlockwise: "anticlockwise",
};
