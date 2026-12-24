import type { Factory } from "../api/generated/Factory";
import type { Line } from "../api/generated/Line";

/** The line of the configuration with this key; undefined when there is none. */
export function configuredLine(factory: Factory, lineKey: string): Line | undefined {
  return factory.lines.find((line) => line.key === lineKey);
}
