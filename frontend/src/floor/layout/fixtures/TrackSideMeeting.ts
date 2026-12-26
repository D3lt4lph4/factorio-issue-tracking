import type { NamedMembers } from "../../../namedMembers";

/** How two sides of two tracks lie: apart, crossing at a right angle where both are straight, or sharing ground in any other way. */
export type TrackSideMeeting = "apart" | "crossing" | "sharedGround";
export const TrackSideMeeting: NamedMembers<TrackSideMeeting> = {
  Apart: "apart",
  Crossing: "crossing",
  SharedGround: "sharedGround",
};
