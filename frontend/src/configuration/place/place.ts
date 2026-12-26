// A place in a written configuration: the keys and list positions leading to a field or a thing, as the back end's faults name it.
import type { PlacedFault } from "../../api/generated/PlacedFault";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";

export type Place = PlacedFault["place"];

/** The place as one text, to compare two of them. */
export function placeText(place: Place): string {
  return JSON.stringify(place);
}

/** The id, in the page, of what is shown for the place. */
export function placeElementId(place: Place): string {
  return ["place", ...place].map((pathPart: string | number): string => encodeURIComponent(pathPart)).join("/");
}

/** The place of the key a line or a client is listed under. The page shows the key as a field of the thing, although the document has no such field. */
export function keyPlace(keyedThingPlace: Place): Place {
  return [...keyedThingPlace, "key"];
}

/** The place itself, then what it is part of, up to the whole configuration. */
export function placeWithParents(place: Place): Place[] {
  return Array.from({ length: place.length + 1 }, (_: undefined, removedPartCount: number): (string | number)[] =>
    place.slice(0, place.length - removedPartCount),
  );
}

/** What the configuration holds at the place; undefined when it holds nothing there. */
export function heldAtPlace(writtenFloorConfiguration: WrittenFloorConfiguration, place: Place): unknown {
  let heldPart: unknown = writtenFloorConfiguration;
  for (const pathPart of place) {
    if (typeof heldPart !== "object" || heldPart === null || !Object.hasOwn(heldPart, pathPart)) {
      return undefined;
    }
    heldPart = (heldPart as Record<string | number, unknown>)[pathPart];
  }
  return heldPart;
}
