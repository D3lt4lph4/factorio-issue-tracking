import type { NamedMembers } from "../../namedMembers";

/** What the key of a new thing starts with. */
export type KeyPrefix = "line" | "client";
export const KeyPrefix: NamedMembers<KeyPrefix> = {
  Line: "line",
  Client: "client",
};
