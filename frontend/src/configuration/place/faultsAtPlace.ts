// Which of the faults concern a place.
import type { PlacedFault } from "../../api/generated/PlacedFault";
import { type Place, placeText, placeWithParents } from "./place";

/** The faults of exactly this place. */
export function faultsAtPlace(placedFaults: PlacedFault[], place: Place): PlacedFault[] {
  return placedFaults.filter((placedFault: PlacedFault): boolean => placeText(placedFault.place) === placeText(place));
}

/** The faults of this place and of every part of it. */
export function faultsWithinPlace(placedFaults: PlacedFault[], place: Place): PlacedFault[] {
  return placedFaults.filter((placedFault: PlacedFault): boolean =>
    placeWithParents(placedFault.place).some((surroundingPlace: (string | number)[]): boolean => placeText(surroundingPlace) === placeText(place)),
  );
}

/** The keys of the lines with a fault. */
export function faultyLineKeys(placedFaults: PlacedFault[]): string[] {
  return placedFaults.flatMap(({ place: [sectionKey, lineKey] }: PlacedFault): string[] => (sectionKey === "lines" && lineKey !== undefined ? [String(lineKey)] : []));
}
