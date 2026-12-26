import type { NamedMembers } from "../namedMembers";

/** Which clients the filter keeps: any client, or one of them. */
export type ClientChoiceKind = "any" | "one";
export const ClientChoiceKind: NamedMembers<ClientChoiceKind> = {
  Any: "any",
  One: "one",
};
