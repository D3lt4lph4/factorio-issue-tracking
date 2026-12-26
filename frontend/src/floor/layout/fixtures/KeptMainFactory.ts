import type { NamedMembers } from "../../../namedMembers";

/** What a made-up floor keeps of its main factory. */
export type KeptMainFactory = "withOre" | "withoutOre" | "absent";
export const KeptMainFactory: NamedMembers<KeptMainFactory> = {
  WithOre: "withOre",
  WithoutOre: "withoutOre",
  Absent: "absent",
};
