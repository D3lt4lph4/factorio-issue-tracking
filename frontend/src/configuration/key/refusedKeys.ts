// The keys typed but not taken: the thing keeps its earlier key, and the field what was typed, until another is typed.
import { type Ref, ref } from "vue";
import type { PlacedFault } from "../../api/generated/PlacedFault";
import { type Place, placeText } from "../place/place";

export interface RefusedKey {
  typedKey: string;
  placedFault: PlacedFault;
}

export const refusedKeys: Ref<RefusedKey[]> = ref([]);

export function refusedKeyAt(place: Place): RefusedKey | undefined {
  return refusedKeys.value.find(({ placedFault }) => placeText(placedFault.place) === placeText(place));
}

/** Notes the refused key in place of the one refused before in the same field. */
export function refuseKey(refusedKey: RefusedKey): void {
  forgetRefusedKeyAt(refusedKey.placedFault.place);
  refusedKeys.value.push(refusedKey);
}

export function forgetRefusedKeyAt(place: Place): void {
  refusedKeys.value = refusedKeys.value.filter(({ placedFault }) => placeText(placedFault.place) !== placeText(place));
}

/** To be called when things of a list section are renumbered: the places noted are no longer theirs. */
export function forgetRefusedKeysOfSection(sectionKey: string): void {
  refusedKeys.value = refusedKeys.value.filter(({ placedFault }) => placedFault.place[0] !== sectionKey);
}
