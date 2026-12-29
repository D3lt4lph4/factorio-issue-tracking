// The clients of GET and PUT /api/floor-configuration, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd, FailedAnswerError } from "./askBackEnd";
import { ConfigurationSaveState } from "./ConfigurationSaveState";
import type { ConfigurationRefusal } from "./generated/ConfigurationRefusal";
import type { WrittenFloorConfiguration } from "./generated/WrittenFloorConfiguration";
import { HttpMethod } from "./HttpMethod";

const FLOOR_CONFIGURATION_PATH: string = "/api/floor-configuration";
const REFUSED_STATUS: number = 422;

/** What became of a configuration sent to be saved: in force from now on, or refused with its faults and nothing stored. */
export type ConfigurationSaveOutcome =
  | { state: typeof ConfigurationSaveState.Saved }
  | { state: typeof ConfigurationSaveState.Refused; configurationRefusal: ConfigurationRefusal };

/** The configuration in force as it was written, for editing. */
export function fetchWrittenFloorConfiguration(): Promise<WrittenFloorConfiguration> {
  return askBackEnd(HttpMethod.GET, FLOOR_CONFIGURATION_PATH);
}

/** Checks and saves a configuration. Throws when it could not be checked or stored; faults are no error but a refusal. */
export async function saveWrittenFloorConfiguration(
  writtenFloorConfiguration: WrittenFloorConfiguration,
): Promise<ConfigurationSaveOutcome> {
  try {
    await askBackEnd<WrittenFloorConfiguration>(HttpMethod.PUT, FLOOR_CONFIGURATION_PATH, writtenFloorConfiguration);
    return { state: ConfigurationSaveState.Saved };
  } catch (error) {
    if (error instanceof FailedAnswerError && error.status === REFUSED_STATUS) {
      return { state: ConfigurationSaveState.Refused, configurationRefusal: error.answer as ConfigurationRefusal };
    }
    throw error;
  }
}
