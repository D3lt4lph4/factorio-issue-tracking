import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { Line } from "../api/generated/Line";

/** The line of the configuration with this key; undefined when there is none. */
export function configuredLine(floorConfiguration: FloorConfiguration, lineKey: string): Line | undefined {
  return floorConfiguration.lines.find((line: Line): boolean => line.key === lineKey);
}
