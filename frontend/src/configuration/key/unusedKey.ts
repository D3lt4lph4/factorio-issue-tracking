import type { KeyPrefix } from "./KeyPrefix";

/** The key for a new thing: `line-3` when `line-1` and `line-2` are taken. */
export function unusedKey(keyPrefix: KeyPrefix, takenKeys: string[]): string {
  let keyNumber: number = 1;
  while (takenKeys.includes(`${keyPrefix}-${keyNumber}`)) {
    keyNumber += 1;
  }
  return `${keyPrefix}-${keyNumber}`;
}
