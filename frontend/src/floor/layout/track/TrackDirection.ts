import type { NamedMembers } from "../../../namedMembers";

/** The two directions of a track, and of the corridors it runs in: from side to side, or from top to bottom. */
export type TrackDirection = "level" | "upright";
export const TrackDirection: NamedMembers<TrackDirection> = {
  Level: "level",
  Upright: "upright",
};
