// The client of GET /api/floor-configuration when it is asked for as YAML. It must not contain anything about other routes.
import { askBackEndForText } from "./askBackEnd";

/** The back end answers JSON to a request that does not name it. */
const YAML_MEDIA_TYPE: string = "application/yaml";

/** The configuration in force as the text of a `factory.yaml`, without comments. */
export function fetchExportedFloorConfiguration(): Promise<string> {
  return askBackEndForText("/api/floor-configuration", YAML_MEDIA_TYPE);
}
