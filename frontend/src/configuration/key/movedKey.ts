import { withMovedPart } from "../list/movedPart";

export interface KeyMove {
  movedKey: string;
  /** The key whose position it takes; that one, and those between, shift by one. */
  neighbourKey: string;
}

/** The same things under the same keys, one of them at another position. */
export function withMovedKey<Thing>(thingByKey: Record<string, Thing>, { movedKey, neighbourKey }: KeyMove): Record<string, Thing> {
  const keys: string[] = Object.keys(thingByKey);
  const keyedThings: [string, Thing][] = withMovedPart(Object.entries(thingByKey), { movedIndex: keys.indexOf(movedKey), takenIndex: keys.indexOf(neighbourKey) });
  return Object.fromEntries(keyedThings);
}
