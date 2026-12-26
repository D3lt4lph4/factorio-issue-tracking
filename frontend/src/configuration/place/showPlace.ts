import { nextTick } from "vue";
import { openedLineKeys } from "../line/openedLineKeys";
import { type Place, placeElementId, placeWithParents } from "./place";

/** Brings the place into view and puts the cursor in its field, opening its line; without a field of its own, the nearest thing it is part of. */
export async function showPlace(place: Place): Promise<void> {
  const [sectionKey, lineKey]: Place = place;
  if (sectionKey === "lines" && lineKey !== undefined) {
    openedLineKeys.value.add(String(lineKey));
  }
  await nextTick();
  const placeElement: HTMLElement | undefined = placeWithParents(place)
    .map((candidatePlace: (string | number)[]): HTMLElement | null => document.getElementById(placeElementId(candidatePlace)))
    .find((element: HTMLElement | null): element is HTMLElement => element !== null);
  placeElement?.scrollIntoView({ block: "start" });
  placeElement?.querySelector<HTMLElement>("input, select, button")?.focus({ preventScroll: true });
}
