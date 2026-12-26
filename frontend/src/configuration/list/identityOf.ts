import { toRaw } from "vue";

const identityNumberByThing: WeakMap<object, number> = new WeakMap();
let givenIdentityCount: number = 0;

/** A number that stays with the thing when it is moved or renamed, so that its fields on the page stay with it too. */
export function identityOf(thing: object): number {
  const rawThing: object = toRaw(thing);
  const knownIdentityNumber: number | undefined = identityNumberByThing.get(rawThing);
  if (knownIdentityNumber !== undefined) {
    return knownIdentityNumber;
  }
  givenIdentityCount += 1;
  identityNumberByThing.set(rawThing, givenIdentityCount);
  return givenIdentityCount;
}
