export interface KeyRenaming {
  earlierKey: string;
  newKey: string;
}

/** The same things under the same keys in the same order, but for the one renamed, which keeps its position. */
export function withRenamedKey<Thing>(thingByKey: Record<string, Thing>, { earlierKey, newKey }: KeyRenaming): Record<string, Thing> {
  return Object.fromEntries(Object.entries(thingByKey).map(([key, thing]: [string, Thing]): [string, Thing] => [key === earlierKey ? newKey : key, thing]));
}
