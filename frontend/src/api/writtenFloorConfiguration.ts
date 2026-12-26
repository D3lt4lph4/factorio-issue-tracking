// The clients of GET and PUT /api/floor-configuration/written, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd, FailedAnswerError } from "./askBackEnd";
import { ConfigurationSaveState } from "./ConfigurationSaveState";
import type { ConfigurationRefusal } from "./generated/ConfigurationRefusal";
import type { FloorConfiguration } from "./generated/FloorConfiguration";
import type { WrittenConfigurationInForce } from "./generated/WrittenConfigurationInForce";
import type { WrittenFloorConfiguration } from "./generated/WrittenFloorConfiguration";
import { HttpMethod } from "./HttpMethod";

const WRITTEN_CONFIGURATION_PATH: string = "/api/floor-configuration/written";
const REFUSED_STATUS: number = 422;

/** What became of a configuration sent to be saved: in force from now on, or refused with its faults and nothing stored. */
export type ConfigurationSaveOutcome =
  | { state: typeof ConfigurationSaveState.Saved; floorConfiguration: FloorConfiguration }
  | { state: typeof ConfigurationSaveState.Refused; configurationRefusal: ConfigurationRefusal };

/** The configuration in force as it was written, for editing, with the faults it has when the checks changed since. */
export function fetchWrittenFloorConfiguration(): Promise<WrittenConfigurationInForce> {
  return askBackEnd(HttpMethod.GET, WRITTEN_CONFIGURATION_PATH);
}

/** Checks and saves a configuration. Throws when it could not be checked or stored; faults are no error but a refusal. */
export async function saveWrittenFloorConfiguration(
  writtenFloorConfiguration: WrittenFloorConfiguration,
): Promise<ConfigurationSaveOutcome> {
  try {
    const floorConfiguration: FloorConfiguration = await askBackEnd<FloorConfiguration>(
      HttpMethod.PUT,
      WRITTEN_CONFIGURATION_PATH,
      writtenFloorConfiguration,
    );
    return { state: ConfigurationSaveState.Saved, floorConfiguration };
  } catch (error) {
    if (error instanceof FailedAnswerError && error.status === REFUSED_STATUS) {
      return { state: ConfigurationSaveState.Refused, configurationRefusal: error.answer as ConfigurationRefusal };
    }
    throw error;
  }
}
