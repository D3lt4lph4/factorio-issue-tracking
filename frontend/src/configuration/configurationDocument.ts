// The JSON text of a written configuration, as it is sent and stored.
import type { WrittenFloorConfiguration } from "../api/generated/WrittenFloorConfiguration";

/** Two configurations with the same document are the same configuration: a field left empty is not in it. */
export function configurationDocument(writtenFloorConfiguration: WrittenFloorConfiguration | null): string {
  return JSON.stringify(writtenFloorConfiguration);
}

export function copiedConfiguration(writtenFloorConfiguration: WrittenFloorConfiguration): WrittenFloorConfiguration {
  return JSON.parse(configurationDocument(writtenFloorConfiguration)) as WrittenFloorConfiguration;
}
