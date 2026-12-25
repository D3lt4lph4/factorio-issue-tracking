import type { WrittenFloorConfiguration } from "../api/generated/WrittenFloorConfiguration";

/** What to start again from when what is stored can no longer be read as a configuration. */
export function emptyConfiguration(): WrittenFloorConfiguration {
  return {
    gitlab: { groups: [], projects: [] },
    features: { source: "epic" },
    factories: [],
    lines: {},
    checks: [],
    clients: {},
  };
}
