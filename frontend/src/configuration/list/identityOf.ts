import { toRaw } from "vue";

const identityNumberByThing = new WeakMap<object, number>();
let givenIdentityCount = 0;

/** A number that stays with the thing when it is moved or renamed, so that its fields on the page stay with it too. */
export function identityOf(thing: object): number {
  const rawThing = toRaw(thing);
  const knownIdentityNumber = identityNumberByThing.get(rawThing);
  if (knownIdentityNumber !== undefined) {
    return knownIdentityNumber;
  }
  givenIdentityCount += 1;
  identityNumberByThing.set(rawThing, givenIdentityCount);
  return givenIdentityCount;
}
