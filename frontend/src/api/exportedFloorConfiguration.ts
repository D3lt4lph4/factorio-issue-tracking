// The client of GET /api/floor-configuration/factory.yaml. It must not contain anything about other routes.
import { askBackEndForText } from "./askBackEnd";

/** The configuration in force as the text of a `factory.yaml`, without comments. */
export function fetchExportedFloorConfiguration(): Promise<string> {
  return askBackEndForText("/api/floor-configuration/factory.yaml");
}
