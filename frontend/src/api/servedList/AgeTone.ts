import type { AgeTone as ServedAgeTone } from "../generated/AgeTone";
import type { NamedMembers } from "../../namedMembers";

/** How long a work item has been in its step, against the days expected there. */
export type AgeTone = ServedAgeTone;
export const AgeTone: NamedMembers<AgeTone> = {
  Within: "within",
  UpToTwice: "up_to_twice",
  Beyond: "beyond",
};
