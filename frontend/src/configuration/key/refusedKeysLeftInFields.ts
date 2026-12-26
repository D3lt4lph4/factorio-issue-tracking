// The keys typed but refused. The thing keeps the key it had; its field goes on showing what was typed, with the reason, until a key is accepted there.
import { type Ref, ref } from "vue";
import type { PlacedFault } from "../../api/generated/PlacedFault";
import { type Place, placeText } from "../place/place";

export interface RefusedKey {
  typedKey: string;
  /** Why it is refused, at the place of the field it was typed in. */
  placedFault: PlacedFault;
}

export const refusedKeysLeftInFields: Ref<RefusedKey[]> = ref([]);

/** Undefined when the field shows the key the thing has. */
export function refusedKeyLeftInField(fieldPlace: Place): RefusedKey | undefined {
  return refusedKeysLeftInFields.value.find(({ placedFault }: RefusedKey): boolean => placeText(placedFault.place) === placeText(fieldPlace));
}

/** It takes the place of the one refused before in the same field. */
export function leaveRefusedKeyInFieldWithMessage(refusedKey: RefusedKey): void {
  clearRefusedKeyFromField(refusedKey.placedFault.place);
  refusedKeysLeftInFields.value.push(refusedKey);
}

/** The message goes with it. */
export function clearRefusedKeyFromField(fieldPlace: Place): void {
  refusedKeysLeftInFields.value = refusedKeysLeftInFields.value.filter(({ placedFault }: RefusedKey): boolean => placeText(placedFault.place) !== placeText(fieldPlace));
}

/** To be called when things of a list section are renumbered: the places noted are no longer theirs. */
export function clearRefusedKeysFromFieldsOfSection(sectionKey: string): void {
  refusedKeysLeftInFields.value = refusedKeysLeftInFields.value.filter(({ placedFault }: RefusedKey): boolean => placedFault.place[0] !== sectionKey);
}
