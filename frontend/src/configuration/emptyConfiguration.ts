import type { WrittenFloorConfiguration } from "../api/generated/WrittenFloorConfiguration";
import { FeatureSourceKind } from "../api/servedList/FeatureSourceKind";

/** What to start again from when what is stored can no longer be read as a configuration. */
export function emptyConfiguration(): WrittenFloorConfiguration {
  return {
    gitlab: { groups: [], projects: [] },
    features: { source: FeatureSourceKind.Epic },
    factories: [],
    lines: {},
    main_label_priority: [],
    checks: [],
    clients: {},
  };
}
