import type { KeyedLine } from "../factory/factoryLines";

/** The name of the line; its key while it has none. */
export function shownLineName({ lineKey, writtenLine }: KeyedLine): string {
  return writtenLine.name === "" ? lineKey : writtenLine.name;
}
