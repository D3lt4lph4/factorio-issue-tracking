import type { PlacedFault } from "../../api/generated/PlacedFault";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { heldAtPlace } from "./place";

/** Faults and the configuration they were found in. */
export interface FoundFaults {
  placedFaults: PlacedFault[];
  checkedWrittenFloorConfiguration: WrittenFloorConfiguration;
}

/** The faults whose place still holds what was checked. One whose field was changed since is no longer known to be a fault: the next save tells. */
export function standingFaults(foundFaults: FoundFaults, editedWrittenFloorConfiguration: WrittenFloorConfiguration): PlacedFault[] {
  return foundFaults.placedFaults.filter(({ place }: PlacedFault): boolean => {
    const heldNowText: string = JSON.stringify(heldAtPlace(editedWrittenFloorConfiguration, place));
    const heldWhenCheckedText: string = JSON.stringify(heldAtPlace(foundFaults.checkedWrittenFloorConfiguration, place));
    return heldNowText === heldWhenCheckedText && surroundingThingExists(editedWrittenFloorConfiguration, place);
  });
}

function surroundingThingExists(writtenFloorConfiguration: WrittenFloorConfiguration, place: PlacedFault["place"]): boolean {
  return heldAtPlace(writtenFloorConfiguration, place.slice(0, -1)) !== undefined;
}
