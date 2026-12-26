import type { NamedMembers } from "../namedMembers";

/** What became of a configuration sent to be saved: in force from now on, or refused with nothing stored. */
export type ConfigurationSaveState = "saved" | "refused";
export const ConfigurationSaveState: NamedMembers<ConfigurationSaveState> = {
  Saved: "saved",
  Refused: "refused",
};
